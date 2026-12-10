use emu::{error::EmuError, memory::Mem, sys_reg::SysRegState};
use isa::{Cause, Instruction as I, Sysreg};

mod control_flow;
mod convert;
mod fixnum;
mod frame;
mod heap;
mod misc;
mod raw_arith;
mod raw_mem;
mod stack;
mod system;

/// 指令執行完之後 pc 要怎麼處理
pub(crate) enum Control {
    /// 一般情況：pc += 4
    Next,
    /// 指令自己已經設定好 pc（jmp / call / ret / trap ...）
    Jumped,
    /// 停機，結束主迴圈
    Halt,
    /// 巢狀錯誤，結束主迴圈
    DoubleFault,
}

type ExecResult = Result<Control, EmuError>;

pub(crate) struct Machine {
    pub mem: Mem,
    pub reg: SysRegState,
    pub pc: u32,

    pub vblank_counter: u32,
}

impl Machine {
    pub(crate) fn new() -> Self {
        Self {
            mem: Mem::default(),
            reg: SysRegState::default(),
            pc: 0,
            vblank_counter: 0,
        }
    }

    pub fn trigger_vblank(&mut self) -> Option<Box<[u32; 2400]>> {
        self.vblank_counter = 0;
        self.mem.trigger_vblank()
    }

    fn in_trap(&mut self) -> Result<bool, EmuError> {
        let reg = self.reg.read(Sysreg::Status)?;
        Ok((reg >> 1) & 1 == 1)
    }

    fn push_stack(&mut self, value: u32) -> Result<(), EmuError> {
        let sp = self.reg.read(Sysreg::Sp)?;
        if !sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Sp,
                value: sp,
            });
        }
        self.mem.write_u32(sp, value)?;
        self.reg.write(Sysreg::Sp, sp + 4);

        Ok(())
    }

    fn pop_stack(&mut self) -> Result<u32, EmuError> {
        let sp = self.reg.read(Sysreg::Sp)?;
        if !sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Sp,
                value: sp,
            });
        }
        let result = self.mem.read_u32(sp - 4)?;
        self.reg.write(Sysreg::Sp, sp - 4);

        Ok(result)
    }

    fn stack_nth(&mut self, nth: u32) -> Result<u32, EmuError> {
        let sp = self.reg.read(Sysreg::Sp)?;
        if !sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Sp,
                value: sp,
            });
        }
        let result = self.mem.read_u32(sp - 4 * nth)?;
        Ok(result)
    }
    fn stack_nth_write(&mut self, nth: u32, value: u32) -> Result<(), EmuError> {
        let sp = self.reg.read(Sysreg::Sp)?;
        if !sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Sp,
                value: sp,
            });
        }
        self.mem.write_u32(sp - 4 * nth, value)?;
        Ok(())
    }

    pub(crate) fn trap(&mut self, cause: Cause, explicit: bool) -> Result<Control, EmuError> {
        if self.in_trap()? {
            self.reg.write(Sysreg::Cause, cause.raw_value().into());

            println!("double fault at {:#010x}", self.pc);
            self.print_register()?;
            return Ok(Control::DoubleFault);
        }

        self.reg.write(Sysreg::Cause, cause.raw_value().into());
        self.reg
            .write(Sysreg::Epc, self.pc + if explicit { 4 } else { 0 });
        let handler_selector: u32 = cause.raw_value().into();
        self.pc = self.reg.read(Sysreg::Tvec)? + handler_selector * 4;
        let status = self.reg.read(Sysreg::Status)?;
        self.reg.write(Sysreg::Status, status | 1u32 << 1);

        Ok(Control::Jumped)
    }

    pub(crate) fn print_register(&mut self) -> Result<(), EmuError> {
        use Sysreg as S;
        for r in [
            S::Sp,
            S::Fp,
            S::Hp,
            S::Hl,
            S::Env,
            S::Tvec,
            S::Epc,
            S::Cause,
            S::Gb,
            S::Status,
        ] {
            self.reg.print(r);
        }

        print!("stack ");
        let mut sp_bottom = 0x0001_0000;
        let sp_top = self.reg.read(S::Sp).unwrap();
        if sp_bottom == sp_top {
            print!(" (empty)");
        } else {
            while sp_bottom + 4 <= sp_top {
                let value = self.mem.read_u32(sp_bottom)?;
                print!(" {value:#010x}");
                sp_bottom += 4;
            }
        }
        println!();

        Ok(())
    }

    pub(crate) fn execute(&mut self, inst: I) -> ExecResult {
        match inst {
            I::Nop => self.op_nop(),
            I::Halt => self.op_halt(),

            // system
            I::Trap(cause) => self.op_trap(cause),
            I::Iret => self.op_iret(),
            I::Rdreg(r) => self.op_rdreg(r),
            I::Wrreg(r) => self.op_wrreg(r),
            I::In => self.op_in(),
            I::Out => self.op_out(),

            // stack
            I::Pushi(v) => self.op_pushi(v),
            I::Pushraw(v) => self.op_pushraw(v),
            I::Pushspecial(s) => self.op_pushspecial(s),
            I::Pushcode(a) => self.op_pushcode(a),
            I::Dup => self.op_dup(),
            I::Drop => self.op_drop(),
            I::Swap => self.op_swap(),
            I::Over => self.op_over(),
            I::Rot => self.op_rot(),
            I::Pick(n) => self.op_pick(n),
            I::Pushptr { tag, addr } => self.op_pushptr(tag, addr),

            // raw arithmetic
            I::Radd => self.op_radd(),
            I::Rsub => self.op_rsub(),
            I::Rand => self.op_rand(),
            I::Ror => self.op_ror(),
            I::Rxor => self.op_rxor(),
            I::Rnot => self.op_rnot(),
            I::Rshl => self.op_rshl(),
            I::Rshr => self.op_rshr(),
            I::Rsar => self.op_rsar(),
            I::Req => self.op_req(),
            I::Rult => self.op_rult(),
            I::Rslt => self.op_rslt(),

            // fixnum arithmetic
            I::Fxadd => self.op_fxadd(),
            I::Fxsub => self.op_fxsub(),
            I::Fxeq => self.op_fxeq(),
            I::Fxlt => self.op_fxlt(),
            I::Fxmul => self.op_fxmul(),
            I::Fxdiv => self.op_fxdiv(),
            I::Fxmod => self.op_fxmod(),
            I::Fxneg => self.op_fxneg(),
            I::Fxle => self.op_fxle(),
            I::Fxgt => self.op_fxgt(),
            I::Fxge => self.op_fxge(),

            // conversion / tags
            I::Rawfix => self.op_rawfix(),
            I::Codeaddr => self.op_codeaddr(),
            I::Fixraw => self.op_fixraw(),
            I::Eq => self.op_eq(),
            I::Tagof => self.op_tagof(),
            I::Ptraddr => self.op_ptraddr(),
            I::Settag(tag) => self.op_settag(tag),
            I::Tagp(tag) => self.op_tagp(tag),

            // control flow
            I::Jmp(a) => self.op_jmp(a),
            I::JmpStar => self.op_jmp_star(),
            I::Brnil(a) => self.op_brnil(a),
            I::Brtrue(a) => self.op_brtrue(a),
            I::Call { target, argc } => self.op_call(target, argc),
            I::Callc { argc } => self.op_callc(argc),
            I::Ret => self.op_ret(),
            I::Tailcall { target, argc } => self.op_tailcall(target, argc),
            I::Tailcallc { argc } => self.op_tailcallc(argc),

            // raw memory
            I::Load8 => self.op_load8(),
            I::Load16 => self.op_load16(),
            I::Load32 => self.op_load32(),
            I::Store8 => self.op_store8(),
            I::Store16 => self.op_store16(),
            I::Store32 => self.op_store32(),
            I::LoadAbs(a) => self.op_load_abs(a),
            I::StoreAbs(a) => self.op_store_abs(a),

            // heap objects
            I::Cons => self.op_cons(),
            I::Car => self.op_car(),
            I::Cdr => self.op_cdr(),
            I::Rplaca => self.op_rplaca(),
            I::Rplacd => self.op_rplacd(),
            I::Alloc { otype, len } => self.op_alloc(otype, len),
            I::Allocv(otype) => self.op_allocv(otype),
            I::Objref => self.op_objref(),
            I::Objset => self.op_objset(),
            I::Objlen => self.op_objlen(),
            I::Objtype => self.op_objtype(),

            // frames / env / closures / globals
            I::Enter(n) => self.op_enter(n),
            I::Ldarg(i) => self.op_ldarg(i),
            I::Starg(i) => self.op_starg(i),
            I::Ldlocal(i) => self.op_ldlocal(i),
            I::Stlocal(i) => self.op_stlocal(i),
            I::Ldenv(i) => self.op_ldenv(i),
            I::Stenv(i) => self.op_stenv(i),
            I::Makeenv(n) => self.op_makeenv(n),
            I::Makeclosure(a) => self.op_makeclosure(a),
            I::Closureenv => self.op_closureenv(),
            I::Closurecode => self.op_closurecode(),
            I::Ldglobal(i) => self.op_ldglobal(i),
            I::Stglobal(i) => self.op_stglobal(i),
            I::Argc => self.op_argc(),
            I::Argref => self.op_argref(),
        }
    }
}
