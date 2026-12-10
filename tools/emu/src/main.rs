mod machine;

use std::process::ExitCode;

use emu::{asm_parser, error::EmuError};
use isa::{Cause, DecodeError, Instruction as I};
use machine::{Control, Machine};

fn main_loop(machine: &mut Machine, program: Vec<u32>) -> Result<ExitCode, EmuError> {
    machine.mem.write_words(0, &program)?;

    loop {
        if !machine.pc.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Pc,
                value: machine.pc,
            });
        }
        let raw = machine.mem.read_u32(machine.pc)?;
        match I::decode(raw) {
            Ok(inst) => match machine.execute(inst)? {
                Control::Next => machine.pc += 4,
                Control::Jumped => {}
                Control::Halt => return Ok(ExitCode::SUCCESS),
                Control::DoubleFault => return Ok(ExitCode::FAILURE),
            },
            Err(DecodeError::Unimpl { .. }) => {
                let ctrl = machine.trap(Cause::Unimpl, false)?;
                match ctrl {
                    Control::Next => machine.pc += 4,
                    Control::Jumped => {}
                    Control::Halt => return Ok(ExitCode::SUCCESS),
                    Control::DoubleFault => return Ok(ExitCode::FAILURE),
                }
            }
            Err(DecodeError::ReservedSysreg { .. }) => {
                let ctrl = machine.trap(Cause::Invalid, false)?;
                match ctrl {
                    Control::Next => machine.pc += 4,
                    Control::Jumped => {}
                    Control::Halt => return Ok(ExitCode::SUCCESS),
                    Control::DoubleFault => return Ok(ExitCode::FAILURE),
                }
            }
            Err(err) => return Err(err.into()),
        }
    }
}

fn main() -> ExitCode {
    let mut machine = Machine::new();
    let program = match asm_parser::parse() {
        Ok(v) => v,
        Err(err) => return err,
    };
    if program.len() * 4 > 0xFF00 {
        eprintln!("Program too big!");
        return ExitCode::from(64);
    }

    let emu_result = main_loop(&mut machine, program);
    if let Err(err) = emu_result {
        let pc = machine.pc;
        print!("error at {pc:#010x}: {err}");
        println!();
        let _ = machine.print_register();

        ExitCode::from(2)
    } else {
        emu_result.unwrap()
    }
}
