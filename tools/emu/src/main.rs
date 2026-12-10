mod machine;
mod output;

use std::io::Write;
use std::{fs::File, io::BufWriter, process::ExitCode};

use clap::Parser;
use emu::{asm_parser, error::EmuError};
use isa::Sysreg;
use isa::{Cause, DecodeError, Instruction as I};
use machine::{Control, Machine};

fn main_loop(
    machine: &mut Machine,
    program: Vec<u32>,
    trace_writer: &mut Option<BufWriter<File>>,
) -> Result<ExitCode, EmuError> {
    let mut display_frame_counter = 0;

    // Load program
    machine.mem.write_words(0, &program)?;

    loop {
        // Check pc is aligned
        let pc = machine.pc;
        if !pc.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Pc,
                value: machine.pc,
            });
        }

        // Fetch instruction
        let raw = machine.mem.read_u32(pc)?;

        // Decode instruction, then run
        let control = match I::decode(raw) {
            Ok(inst) => machine.execute(inst)?,
            Err(DecodeError::Unimpl { .. }) => machine.trap(Cause::Unimpl, false)?,
            Err(DecodeError::ReservedSysreg { .. }) => machine.trap(Cause::Invalid, false)?,
            Err(err) => return Err(err.into()),
        };

        // Write trace result, if requested
        if let Some(writer) = trace_writer {
            let sp = machine.reg.read(Sysreg::Sp).unwrap();
            let tos = if sp == 0x00010000 {
                "--------".to_string()
            } else {
                match machine.mem.peek_u32(sp - 4) {
                    Ok(v) => format!("{v:08x}").to_string(),
                    Err(_) => String::from("--------"),
                }
            };

            let line = format!("{pc:08x} {raw:08x} {sp:08x} {tos}\n");
            if let Err(e) = writer.write_all(&line.into_bytes()) {
                eprintln!("{e}");
                return Ok(ExitCode::from(64));
            }
        }

        // Handle instruction result
        match control {
            Control::Next => machine.pc += 4,
            Control::Jumped => {}
            Control::Halt => return Ok(ExitCode::SUCCESS),
            Control::DoubleFault => return Ok(ExitCode::FAILURE),
        };

        // Manual simulate vblank
        machine.vblank_counter += 1;
        if machine.vblank_counter >= 84000
            && let Some(frame) = machine.trigger_vblank()
        {
            output::save_frame(display_frame_counter, &frame);
            display_frame_counter += 1;
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    file_path: String,

    #[arg(short, long)]
    trace: Option<String>,
}

fn main() -> ExitCode {
    let Ok(cli) = Cli::try_parse() else {
        return ExitCode::from(64);
    };

    let mut trace_writer = match cli.trace {
        Some(trace_file_path) => {
            let Ok(file) = File::create(trace_file_path) else {
                return ExitCode::from(64);
            };
            Some(BufWriter::new(file))
        }
        None => None,
    };

    // Make a new machine
    let mut machine = Machine::new();

    // Parse program assembly
    let program = match asm_parser::parse(cli.file_path) {
        Ok(v) => v,
        Err(err) => return err,
    };
    if program.len() * 4 > 0xFF00 {
        eprintln!("Program too big!");
        return ExitCode::from(64);
    }

    // Run the emulator
    let emu_result = main_loop(&mut machine, program, &mut trace_writer);

    if let Some(mut w) = trace_writer
        && let Err(e) = w.flush()
    {
        eprintln!("{e}");
        return ExitCode::from(64);
    }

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
