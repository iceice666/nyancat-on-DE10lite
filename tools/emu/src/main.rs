mod machine;
mod output;

use std::io::Write;
use std::{fs::File, io::BufWriter, process::ExitCode};

use clap::Parser;
use clap::error::ErrorKind;
use emu::{asm_parser, error::EmuError};
use isa::{Cause, DecodeError, Instruction as I};
use machine::{Control, Machine};

fn main_loop(
    machine: &mut Machine,
    program: Vec<u32>,
    trace_writer: &mut Option<BufWriter<File>>,
    max_steps_countdown: &mut Option<u64>,
    is_min: bool,
) -> Result<ExitCode, EmuError> {
    let mut display_frame_counter = 0;

    // Load program
    machine.mem.write_words(0, &program)?;

    loop {
        // Check step limit
        if let Some(cd) = max_steps_countdown
            && *cd == 0
        {
            output::print_step_limit(machine.pc);
            if let Err(err) = output::print_final_state(machine) {
                eprintln!("{err}");
                return Ok(ExitCode::from(2));
            }
            return Ok(ExitCode::from(3));
        }

        let control;

        // Check if need to handle vblank
        let status = machine.reg.read(isa::Sysreg::Status)?;
        if status & 0b11 == 0b01 && machine.mem.handle_vblank() {
            control = machine.trap(Cause::Vblank, false)?;
            machine.mem.reset_vblank();
        } else {
            if let Some(cd) = max_steps_countdown {
                *cd -= 1;
            }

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

            // Decode instruction
            let inst = I::decode(raw);

            // Check instruction, run if no problem
            control = match inst {
                Err(err) => match err {
                    DecodeError::Unimpl { .. } => machine.trap(Cause::Unimpl, false)?,
                    DecodeError::ReservedSysreg { .. } => machine.trap(Cause::Invalid, false)?,
                    DecodeError::UnknownField { field, value } => match field {
                        isa::FieldKind::Cause => return Err(EmuError::UnknownCause { value }),
                        isa::FieldKind::Special => return Err(EmuError::UnknownSpecial { value }),
                        isa::FieldKind::Otype => return Err(EmuError::UnknownOtype { value }),
                    },
                },
                Ok(inst) => {
                    if inst.is_opt() && is_min {
                        machine.trap(Cause::Unimpl, false)?
                    } else {
                        machine.execute(inst)?
                    }
                }
            };

            // Write trace result, if requested
            if let Some(writer) = trace_writer
                && let Err(e) = output::write_trace_line(writer, machine, pc, raw)
            {
                eprintln!("{e}");
                return Ok(ExitCode::from(64));
            }

            // Manual simulate vblank
            machine.vblank_counter += 1;
            if machine.vblank_counter >= 84000
                && let Some(frame) = machine.trigger_vblank()
            {
                output::save_frame(display_frame_counter, &frame);
                display_frame_counter += 1;
            }
        }

        // Handle instruction result
        match control {
            Control::Next => machine.pc += 4,
            Control::Jumped => {}
            Control::Halt => return Ok(ExitCode::SUCCESS),
            Control::DoubleFault => return Ok(ExitCode::FAILURE),
        };
    }
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    file_path: String,

    #[arg(short, long)]
    trace: Option<String>,

    #[arg(short, long)]
    max_steps: Option<u64>,

    #[arg(long)]
    min: bool,
}

fn main() -> ExitCode {
    let mut cli = match Cli::try_parse() {
        Ok(v) => v,
        Err(err) => {
            err.print().unwrap();
            match err.kind() {
                ErrorKind::DisplayVersion
                | ErrorKind::DisplayHelp
                | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => return ExitCode::SUCCESS,
                _ => {
                    return ExitCode::from(64);
                }
            }
        }
    };

    let mut trace_writer = match cli.trace {
        Some(trace_file_path) => match File::create(trace_file_path) {
            Ok(file) => Some(BufWriter::new(file)),
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::from(64);
            }
        },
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
    let emu_result = main_loop(
        &mut machine,
        program,
        &mut trace_writer,
        &mut cli.max_steps,
        cli.min,
    );

    if let Some(mut w) = trace_writer
        && let Err(e) = w.flush()
    {
        eprintln!("{e}");
        return ExitCode::from(64);
    }

    if let Err(err) = emu_result {
        output::print_error(machine.pc, &err);
        let _ = output::print_final_state(&mut machine);

        ExitCode::from(2)
    } else {
        emu_result.unwrap()
    }
}
