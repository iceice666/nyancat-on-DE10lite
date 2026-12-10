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
        if let Some(code) = step_limit_reached(machine, max_steps_countdown) {
            return Ok(code);
        }

        // Take the vblank interrupt, or run one instruction
        let control = if vblank_interrupt_ready(machine)? {
            take_vblank_interrupt(machine)?
        } else {
            let (pc, raw, control) = fetch_and_run(machine, max_steps_countdown, is_min)?;

            // Write trace result, if requested
            if let Some(writer) = trace_writer
                && let Err(e) = output::write_trace_line(writer, machine, pc, raw)
            {
                eprintln!("{e}");
                return Ok(ExitCode::from(64));
            }

            tick_vblank(machine, &mut display_frame_counter);
            control
        };

        // Handle instruction result
        match control {
            Control::Next => machine.pc += 4,
            Control::Jumped => {}
            Control::Halt => return Ok(ExitCode::SUCCESS),
            Control::DoubleFault => return Ok(ExitCode::FAILURE),
        };
    }
}

/// When `--max-steps` is used up, prints the step limit line and the final
/// state, and returns the exit code to stop with. Otherwise returns `None`.
fn step_limit_reached(
    machine: &mut Machine,
    max_steps_countdown: &Option<u64>,
) -> Option<ExitCode> {
    if let Some(cd) = max_steps_countdown
        && *cd == 0
    {
        output::print_step_limit(machine.pc);
        if let Err(err) = output::print_final_state(machine) {
            eprintln!("{err}");
            return Some(ExitCode::from(2));
        }
        return Some(ExitCode::from(3));
    }
    None
}

/// Whether a vblank interrupt is taken now: vblank pending, IE = 1 and in_trap = 0.
fn vblank_interrupt_ready(machine: &mut Machine) -> Result<bool, EmuError> {
    let status = machine.reg.read(isa::Sysreg::Status)?;
    Ok(status & 0b11 == 0b01 && machine.mem.handle_vblank())
}

/// Enters the vblank interrupt and clears the pending flag.
fn take_vblank_interrupt(machine: &mut Machine) -> Result<Control, EmuError> {
    let control = machine.trap(Cause::Vblank, false)?;
    machine.mem.reset_vblank();
    Ok(control)
}

/// Counts one step, checks PC, fetches the word at PC and runs it.
/// Returns the PC it ran at, the machine word and what to do next.
fn fetch_and_run(
    machine: &mut Machine,
    max_steps_countdown: &mut Option<u64>,
    is_min: bool,
) -> Result<(u32, u32, Control), EmuError> {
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

    let control = run_decoded(machine, raw, is_min)?;
    Ok((pc, raw, control))
}

/// Decodes `raw` and runs it, or traps or stops as the decode result and
/// `--min` say.
fn run_decoded(machine: &mut Machine, raw: u32, is_min: bool) -> Result<Control, EmuError> {
    // Decode instruction
    let inst = I::decode(raw);

    // Check instruction, run if no problem
    let control = match inst {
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
    Ok(control)
}

/// Counts one instruction toward vblank; at a vblank, swaps frame buffers and
/// saves the displayed frame if it swapped.
fn tick_vblank(machine: &mut Machine, display_frame_counter: &mut u32) {
    // Manual simulate vblank
    machine.vblank_counter += 1;
    if machine.vblank_counter >= 84000
        && let Some(frame) = machine.trigger_vblank()
    {
        output::save_frame(*display_frame_counter, &frame);
        *display_frame_counter += 1;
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
