use emu::{asm_parser, error::Error, memory::Mem, sys_reg::SysRegState};
use isa::Sysreg;

struct Machine {
    pub mem: Mem,
    pub reg: SysRegState,
    pub pc: u32,
    pub in_trap: bool,
}

impl Machine {
    fn new() -> Self {
        Self {
            mem: Mem::default(),
            reg: SysRegState::default(),
            pc: 0,
            in_trap: false,
        }
    }
}

fn main() -> Result<(), Error> {
    let mut machine = Machine::new();
    let program = asm_parser::parse();
    machine.mem.load(0, &program)?;

    loop {
        // fetch instruction
        let inst = {
            let c1 = machine.mem.read(machine.pc)?;
            let c2 = machine.mem.read(machine.pc + 1)?;
            let c3 = machine.mem.read(machine.pc + 2)?;
            let c4 = machine.mem.read(machine.pc + 3)?;

            u32::from_le_bytes([c1, c2, c3, c4])
        };
        // parse instruction
        let inst = isa::Instruction::decode(inst)?;
        // Execute instruction
        match inst {
            isa::Instruction::Nop => (),
            isa::Instruction::Halt => {
                println!("halt at {:#010x}", machine.pc);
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
                    machine.reg.print(r);
                }

                print!("stack ");
                let mut sp_bottom = 0x00010000;
                let sp_top = machine.reg.read(S::Sp).unwrap();
                if sp_bottom == sp_top {
                    println!(" (empty)")
                } else {
                    while sp_bottom < sp_top {
                        let c1 = machine.mem.read(sp_bottom)?;
                        let c2 = machine.mem.read(sp_bottom + 1)?;
                        let c3 = machine.mem.read(sp_bottom + 2)?;
                        let c4 = machine.mem.read(sp_bottom + 3)?;
                        let value = u32::from_le_bytes([c1, c2, c3, c4]);
                        print!(" {value:#010x}");
                        sp_bottom += 4;
                    }
                }

                return Ok(());
            }
            isa::Instruction::Trap(cause) => todo!(),
            isa::Instruction::Iret => todo!(),
            isa::Instruction::Rdreg(sysreg) => todo!(),
            isa::Instruction::Wrreg(sysreg) => todo!(),
            isa::Instruction::In => todo!(),
            isa::Instruction::Out => todo!(),
            isa::Instruction::Pushi(_) => todo!(),
            isa::Instruction::Pushraw(_) => todo!(),
            isa::Instruction::Pushspecial(special) => todo!(),
            isa::Instruction::Pushcode(_) => todo!(),
            isa::Instruction::Dup => todo!(),
            isa::Instruction::Drop => todo!(),
            isa::Instruction::Swap => todo!(),
            isa::Instruction::Over => todo!(),
            isa::Instruction::Rot => todo!(),
            isa::Instruction::Pick(_) => todo!(),
            isa::Instruction::Pushptr { tag, addr } => todo!(),
            isa::Instruction::Radd => todo!(),
            isa::Instruction::Rsub => todo!(),
            isa::Instruction::Rand => todo!(),
            isa::Instruction::Ror => todo!(),
            isa::Instruction::Rxor => todo!(),
            isa::Instruction::Rnot => todo!(),
            isa::Instruction::Rshl => todo!(),
            isa::Instruction::Rshr => todo!(),
            isa::Instruction::Rsar => todo!(),
            isa::Instruction::Req => todo!(),
            isa::Instruction::Rult => todo!(),
            isa::Instruction::Rslt => todo!(),
            isa::Instruction::Fxadd => todo!(),
            isa::Instruction::Fxsub => todo!(),
            isa::Instruction::Fxeq => todo!(),
            isa::Instruction::Fxlt => todo!(),
            isa::Instruction::Fxmul => todo!(),
            isa::Instruction::Fxdiv => todo!(),
            isa::Instruction::Fxmod => todo!(),
            isa::Instruction::Fxneg => todo!(),
            isa::Instruction::Fxle => todo!(),
            isa::Instruction::Fxgt => todo!(),
            isa::Instruction::Fxge => todo!(),
            isa::Instruction::Rawfix => todo!(),
            isa::Instruction::Codeaddr => todo!(),
            isa::Instruction::Fixraw => todo!(),
            isa::Instruction::Eq => todo!(),
            isa::Instruction::Tagof => todo!(),
            isa::Instruction::Ptraddr => todo!(),
            isa::Instruction::Settag(tag) => todo!(),
            isa::Instruction::Tagp(tag) => todo!(),
            isa::Instruction::Jmp(_) => todo!(),
            isa::Instruction::JmpStar => todo!(),
            isa::Instruction::Brnil(_) => todo!(),
            isa::Instruction::Brtrue(_) => todo!(),
            isa::Instruction::Call { target, argc } => todo!(),
            isa::Instruction::Callc { argc } => todo!(),
            isa::Instruction::Ret => todo!(),
            isa::Instruction::Tailcall { target, argc } => todo!(),
            isa::Instruction::Tailcallc { argc } => todo!(),
            isa::Instruction::Load8 => todo!(),
            isa::Instruction::Load16 => todo!(),
            isa::Instruction::Load32 => todo!(),
            isa::Instruction::Store8 => todo!(),
            isa::Instruction::Store16 => todo!(),
            isa::Instruction::Store32 => todo!(),
            isa::Instruction::LoadAbs(_) => todo!(),
            isa::Instruction::StoreAbs(_) => todo!(),
            isa::Instruction::Cons => todo!(),
            isa::Instruction::Car => todo!(),
            isa::Instruction::Cdr => todo!(),
            isa::Instruction::Rplaca => todo!(),
            isa::Instruction::Rplacd => todo!(),
            isa::Instruction::Alloc { otype, len } => todo!(),
            isa::Instruction::Allocv(otype) => todo!(),
            isa::Instruction::Objref => todo!(),
            isa::Instruction::Objset => todo!(),
            isa::Instruction::Objlen => todo!(),
            isa::Instruction::Objtype => todo!(),
            isa::Instruction::Enter(_) => todo!(),
            isa::Instruction::Ldarg(_) => todo!(),
            isa::Instruction::Starg(_) => todo!(),
            isa::Instruction::Ldlocal(_) => todo!(),
            isa::Instruction::Stlocal(_) => todo!(),
            isa::Instruction::Ldenv(_) => todo!(),
            isa::Instruction::Stenv(_) => todo!(),
            isa::Instruction::Makeenv(_) => todo!(),
            isa::Instruction::Makeclosure(_) => todo!(),
            isa::Instruction::Closureenv => todo!(),
            isa::Instruction::Closurecode => todo!(),
            isa::Instruction::Ldglobal(_) => todo!(),
            isa::Instruction::Stglobal(_) => todo!(),
            isa::Instruction::Argc => todo!(),
            isa::Instruction::Argref => todo!(),
        }

        machine.pc += 4;
    }
}
