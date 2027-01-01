use std::io::{Read, Write};
use std::{fs::File, io::BufWriter, process::ExitCode};

use clap::Parser;
use clap::error::ErrorKind;
use emu::machine::Machine;
use emu::memory::sdram::{SDRAM_BYTES, Sdram};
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

    /// File with the contents of SDRAM, from 0x0400_0000 up
    #[arg(long)]
    sdram: Option<String>,

    /// Load a file at a word-aligned byte offset in SDRAM (decimal or 0x hex). Repeatable.
    #[arg(long, num_args = 2, value_names = ["OFFSET", "FILE"])]
    sdram_at: Vec<String>,
}

fn load_sdram(sdram: &mut Sdram, cli: &Cli) -> Result<(), String> {
    let mut load = |offset: usize, path: &str| {
        let mut bytes = Vec::new();
        let limit = SDRAM_BYTES.saturating_sub(offset) + 1;
        File::open(path)
            .and_then(|f| f.take(limit as u64).read_to_end(&mut bytes))
            .map_err(|err| format!("{path}: {err}"))?;
        sdram
            .load_at(offset, &bytes)
            .map_err(|err| format!("{path} at {offset:#x}: {err}"))
    };
    if let Some(path) = &cli.sdram {
        load(0, path)?;
    }
    for pair in cli.sdram_at.chunks_exact(2) {
        let raw = &pair[0];
        let offset = match raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
            Some(hex) => usize::from_str_radix(hex, 16),
            None => raw.parse(),
        }
        .map_err(|_| format!("invalid SDRAM byte offset: {raw}"))?;
        load(offset, &pair[1])?;
    }
    Ok(())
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

    let mut trace_writer = match &cli.trace {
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

    if let Err(err) = load_sdram(&mut machine.mem.sdram, &cli) {
        eprintln!("{err}");
        return ExitCode::from(64);
    }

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
