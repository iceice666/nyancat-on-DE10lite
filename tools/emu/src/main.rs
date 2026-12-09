use emu::{asm_parser, error::Error, memory::Mem, sys_reg::SysRegState};
use isa::{Cause, DecodeError, Instruction as I, Otype, Special, Sysreg, Tag};

/// 指令執行完之後 pc 要怎麼處理
enum Control {
    /// 一般情況：pc += 4
    Next,
    /// 指令自己已經設定好 pc（jmp / call / ret / trap ...）
    Jumped,
    /// 停機，結束主迴圈
    Halt,
}

type ExecResult = Result<Control, Error>;

struct Machine {
    pub mem: Mem,
    pub reg: SysRegState,
    pub pc: u32,
}

impl Machine {
    fn new() -> Self {
        Self {
            mem: Mem::default(),
            reg: SysRegState::default(),
            pc: 0,
        }
    }

    fn in_trap(&mut self) -> Result<bool, Error> {
        let reg = self.reg.read(Sysreg::Status)?;
        Ok((reg >> 1) & 1 == 1)
    }

    fn read_u32(&self, addr: u32) -> Result<u32, Error> {
        Ok(u32::from_le_bytes([
            self.mem.read(addr)?,
            self.mem.read(addr + 1)?,
            self.mem.read(addr + 2)?,
            self.mem.read(addr + 3)?,
        ]))
    }

    fn write_u32(&mut self, addr: u32, value: u32) -> Result<(), Error> {
        self.mem.load(addr, &value.to_le_bytes())
    }

    fn push_stack(&mut self, value: u32) -> Result<(), Error> {
        let sp = self.reg.read(Sysreg::Sp)?;
        self.write_u32(sp, value)?;
        self.reg.write(Sysreg::Sp, sp + 4);

        Ok(())
    }

    fn pop_stack(&mut self) -> Result<u32, Error> {
        let sp = self.reg.read(Sysreg::Sp)?;
        let result = self.read_u32(sp - 4)?;
        self.reg.write(Sysreg::Sp, sp - 4);

        Ok(result)
    }

    fn stack_nth(&mut self, nth: u32) -> Result<u32, Error> {
        let sp = self.reg.read(Sysreg::Sp)?;
        let result = self.read_u32(sp - 4 * nth)?;
        Ok(result)
    }

    fn trap(&mut self, cause: Cause) -> Result<Control, Error> {
        if self.in_trap()? {
            self.reg.write(Sysreg::Cause, cause.raw_value().into());

            println!("double fault at {:#010x}", self.pc);
            self.print_register()?;
            return Ok(Control::Halt);
        }

        self.reg.write(Sysreg::Cause, cause.raw_value().into());
        self.reg.write(Sysreg::Epc, self.pc);
        let handler_selector: u32 = cause.raw_value().into();
        self.pc = self.reg.read(Sysreg::Tvec)? + handler_selector * 4;
        let status = self.reg.read(Sysreg::Status)?;
        self.reg.write(Sysreg::Status, status | 1u32 << 1);

        Ok(Control::Jumped)
    }

    fn print_register(&mut self) -> Result<(), Error> {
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
            while sp_bottom < sp_top {
                let value = self.read_u32(sp_bottom)?;
                print!(" {value:#010x}");
                sp_bottom += 4;
            }
        }
        println!();

        Ok(())
    }

    fn execute(&mut self, inst: I) -> ExecResult {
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

// ===== misc =====
impl Machine {
    fn op_nop(&mut self) -> ExecResult {
        Ok(Control::Next)
    }

    fn op_halt(&mut self) -> ExecResult {
        println!("halt at {:#010x}", self.pc);

        self.print_register()?;

        Ok(Control::Halt)
    }
}

// ===== system =====
impl Machine {
    fn op_trap(&mut self, _cause: Cause) -> ExecResult {
        todo!()
    }
    fn op_iret(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rdreg(&mut self, _reg: Sysreg) -> ExecResult {
        todo!()
    }
    fn op_wrreg(&mut self, _reg: Sysreg) -> ExecResult {
        todo!()
    }
    fn op_in(&mut self) -> ExecResult {
        todo!()
    }
    fn op_out(&mut self) -> ExecResult {
        todo!()
    }
}

// ===== stack =====
impl Machine {
    fn op_pushi(&mut self, v: i16) -> ExecResult {
        let v = (v as u32) << 3;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    fn op_pushraw(&mut self, v: u16) -> ExecResult {
        let v = v as u32;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    fn op_pushspecial(&mut self, s: Special) -> ExecResult {
        let v = ((s as u32) << 3) | 0b110;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    fn op_pushcode(&mut self, addr: u16) -> ExecResult {
        let v = ((addr as u32) << 3) | 0b101;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    fn op_dup(&mut self) -> ExecResult {
        todo!()
    }
    fn op_drop(&mut self) -> ExecResult {
        todo!()
    }
    fn op_swap(&mut self) -> ExecResult {
        todo!()
    }
    fn op_over(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rot(&mut self) -> ExecResult {
        todo!()
    }
    fn op_pick(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_pushptr(&mut self, tag: Tag, addr: u16) -> ExecResult {
        let v = addr as u32 | u32::from(tag.raw_value());

        self.push_stack(v)?;

        Ok(Control::Next)
    }
}

// ===== raw arithmetic =====
impl Machine {
    fn op_radd(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rsub(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rand(&mut self) -> ExecResult {
        todo!()
    }
    fn op_ror(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rxor(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rnot(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rshl(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rshr(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rsar(&mut self) -> ExecResult {
        todo!()
    }
    fn op_req(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rult(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rslt(&mut self) -> ExecResult {
        todo!()
    }
}

// ===== fixnum arithmetic =====
impl Machine {
    fn op_fxadd(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        let r = a.wrapping_add(b);

        let overflow = ((a ^ r) & (b ^ r)) >> 31 == 1;

        if overflow {
            self.trap(Cause::Overflow)
        } else {
            let _ = self.pop_stack();
            let _ = self.pop_stack();
            self.push_stack(r)?;
            Ok(Control::Next)
        }
    }
    fn op_fxsub(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        let r = a.wrapping_sub(b);

        let overflow = ((a ^ b) & (a ^ r)) >> 31 == 1;

        if overflow {
            self.trap(Cause::Overflow)
        } else {
            let _ = self.pop_stack();
            let _ = self.pop_stack();
            self.push_stack(r)?;
            Ok(Control::Next)
        }
    }
    fn op_fxeq(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;

        let r = match a == b {
            true => Special::True,
            false => Special::Nil,
        };

        self.op_pushspecial(r)
    }
    fn op_fxlt(&mut self) -> ExecResult {
        todo!()
    }
    fn op_fxmul(&mut self) -> ExecResult {
        todo!()
    }
    fn op_fxdiv(&mut self) -> ExecResult {
        todo!()
    }
    fn op_fxmod(&mut self) -> ExecResult {
        todo!()
    }
    fn op_fxneg(&mut self) -> ExecResult {
        let a = self.stack_nth(1)? as i32;
        let r = a.checked_neg();
        match r {
            Some(r) => {
                let _ = self.pop_stack();
                self.push_stack(r as u32)?
            }
            None => return self.trap(Cause::Overflow),
        }

        Ok(Control::Next)
    }
    fn op_fxle(&mut self) -> ExecResult {
        todo!()
    }
    fn op_fxgt(&mut self) -> ExecResult {
        todo!()
    }
    fn op_fxge(&mut self) -> ExecResult {
        todo!()
    }
}

// ===== conversion / tags =====
impl Machine {
    fn op_rawfix(&mut self) -> ExecResult {
        todo!()
    }
    fn op_codeaddr(&mut self) -> ExecResult {
        todo!()
    }
    fn op_fixraw(&mut self) -> ExecResult {
        todo!()
    }
    fn op_eq(&mut self) -> ExecResult {
        todo!()
    }
    fn op_tagof(&mut self) -> ExecResult {
        todo!()
    }
    fn op_ptraddr(&mut self) -> ExecResult {
        todo!()
    }
    fn op_settag(&mut self, _tag: Tag) -> ExecResult {
        todo!()
    }
    fn op_tagp(&mut self, _tag: Tag) -> ExecResult {
        todo!()
    }
}

// ===== control flow =====
impl Machine {
    fn op_jmp(&mut self, target: u16) -> ExecResult {
        self.pc = target as u32;
        Ok(Control::Jumped)
    }
    fn op_jmp_star(&mut self) -> ExecResult {
        todo!()
    }
    fn op_brnil(&mut self, _target: u16) -> ExecResult {
        todo!()
    }
    fn op_brtrue(&mut self, _target: u16) -> ExecResult {
        todo!()
    }
    fn op_call(&mut self, _target: u16, _argc: u8) -> ExecResult {
        todo!()
    }
    fn op_callc(&mut self, _argc: u8) -> ExecResult {
        todo!()
    }
    fn op_ret(&mut self) -> ExecResult {
        todo!()
    }
    fn op_tailcall(&mut self, _target: u16, _argc: u8) -> ExecResult {
        todo!()
    }
    fn op_tailcallc(&mut self, _argc: u8) -> ExecResult {
        todo!()
    }
}

// ===== raw memory =====
impl Machine {
    fn op_load8(&mut self) -> ExecResult {
        todo!()
    }
    fn op_load16(&mut self) -> ExecResult {
        todo!()
    }
    fn op_load32(&mut self) -> ExecResult {
        todo!()
    }
    fn op_store8(&mut self) -> ExecResult {
        todo!()
    }
    fn op_store16(&mut self) -> ExecResult {
        todo!()
    }
    fn op_store32(&mut self) -> ExecResult {
        todo!()
    }
    fn op_load_abs(&mut self, _addr: u16) -> ExecResult {
        todo!()
    }
    fn op_store_abs(&mut self, _addr: u16) -> ExecResult {
        todo!()
    }
}

// ===== heap objects =====
impl Machine {
    fn op_cons(&mut self) -> ExecResult {
        todo!()
    }
    fn op_car(&mut self) -> ExecResult {
        todo!()
    }
    fn op_cdr(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rplaca(&mut self) -> ExecResult {
        todo!()
    }
    fn op_rplacd(&mut self) -> ExecResult {
        todo!()
    }
    fn op_alloc(&mut self, _otype: Otype, _len: u16) -> ExecResult {
        todo!()
    }
    fn op_allocv(&mut self, _otype: Otype) -> ExecResult {
        todo!()
    }
    fn op_objref(&mut self) -> ExecResult {
        todo!()
    }
    fn op_objset(&mut self) -> ExecResult {
        todo!()
    }
    fn op_objlen(&mut self) -> ExecResult {
        todo!()
    }
    fn op_objtype(&mut self) -> ExecResult {
        todo!()
    }
}

// ===== frames / env / closures / globals =====
impl Machine {
    fn op_enter(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_ldarg(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_starg(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_ldlocal(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_stlocal(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_ldenv(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_stenv(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_makeenv(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    fn op_makeclosure(&mut self, _addr: u16) -> ExecResult {
        todo!()
    }
    fn op_closureenv(&mut self) -> ExecResult {
        todo!()
    }
    fn op_closurecode(&mut self) -> ExecResult {
        todo!()
    }
    fn op_ldglobal(&mut self, _n: u16) -> ExecResult {
        todo!()
    }
    fn op_stglobal(&mut self, _n: u16) -> ExecResult {
        todo!()
    }
    fn op_argc(&mut self) -> ExecResult {
        todo!()
    }
    fn op_argref(&mut self) -> ExecResult {
        todo!()
    }
}

fn main_loop(machine: &mut Machine, program: Vec<u8>) -> Result<(), Error> {
    machine.mem.load(0, &program)?;

    loop {
        if !machine.pc.is_multiple_of(4) {
            return Err(Error::MisalignedRegisterValue);
        }
        let raw = machine.read_u32(machine.pc)?;
        match I::decode(raw) {
            Ok(inst) => match machine.execute(inst)? {
                Control::Next => machine.pc += 4,
                Control::Jumped => {}
                Control::Halt => return Ok(()),
            },
            Err(DecodeError::Unimpl { .. }) => {
                let ctrl = machine.trap(Cause::Unimpl)?;
                match ctrl {
                    Control::Next => machine.pc += 4,
                    Control::Jumped => {}
                    Control::Halt => return Ok(()),
                }
            }
            Err(DecodeError::ReservedSysreg { .. }) => {
                let ctrl = machine.trap(Cause::Invalid)?;
                match ctrl {
                    Control::Next => machine.pc += 4,
                    Control::Jumped => {}
                    Control::Halt => return Ok(()),
                }
            }
            Err(err) => return Err(err.into()),
        }
    }
}

fn main() {
    let mut machine = Machine::new();
    let program = asm_parser::parse();
    let Err(result) = main_loop(&mut machine, program) else {
        return;
    };

    let pc = machine.pc;
    print!("error at {pc:#010x}:");
    println!();
    let _ = machine.print_register();
}
