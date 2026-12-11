use std::io::Write;
use std::{fs::File, io::BufWriter, process::ExitCode};

use clap::Parser;
use clap::error::ErrorKind;
use emu::machine::Machine;
use emu::output;
use emu::run::{Step, step};
use emu::{asm_parser, error::EmuError};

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
        match step(
            machine,
            trace_writer,
            max_steps_countdown,
            is_min,
            &mut display_frame_counter,
            &mut output::save_frame,
        )? {
            Step::Continue => {}
            Step::Exit(code) => return Ok(code),
            Step::Halt => return Ok(ExitCode::SUCCESS),
            Step::DoubleFault => return Ok(ExitCode::FAILURE),
        }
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
