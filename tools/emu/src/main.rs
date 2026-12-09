mod machine;

use emu::{asm_parser, error::EmuError};
use isa::{Cause, DecodeError, Instruction as I};
use machine::{Control, Machine};

fn main_loop(machine: &mut Machine, program: Vec<u8>) -> Result<(), EmuError> {
    machine.mem.load(0, &program)?;

    loop {
        if !machine.pc.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue);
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
