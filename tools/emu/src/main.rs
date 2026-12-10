mod machine;
mod output;

use std::process::ExitCode;

use emu::{asm_parser, error::EmuError};
use isa::{Cause, DecodeError, Instruction as I};
use machine::{Control, Machine};

fn main_loop(machine: &mut Machine, program: Vec<u32>) -> Result<ExitCode, EmuError> {
    let mut display_frame_counter = 0;

    machine.mem.write_words(0, &program)?;

    loop {
        if !machine.pc.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Pc,
                value: machine.pc,
            });
        }
        let raw = machine.mem.read_u32(machine.pc)?;
        let control = match I::decode(raw) {
            Ok(inst) => machine.execute(inst)?,
            Err(DecodeError::Unimpl { .. }) => machine.trap(Cause::Unimpl, false)?,
            Err(DecodeError::ReservedSysreg { .. }) => machine.trap(Cause::Invalid, false)?,
            Err(err) => return Err(err.into()),
        };

        match control {
            Control::Next => machine.pc += 4,
            Control::Jumped => {}
            Control::Halt => return Ok(ExitCode::SUCCESS),
            Control::DoubleFault => return Ok(ExitCode::FAILURE),
        };

        machine.vblank_counter += 1;
        if machine.vblank_counter >= 84000
            && let Some(frame) = machine.trigger_vblank()
        {
            output::save_frame(display_frame_counter, &frame);
            display_frame_counter += 1;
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
