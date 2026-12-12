use std::{
    fs::File,
    io::{BufWriter, Write},
    process::ExitCode,
};

use asm::{Diagnostic, assemble};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    #[arg(required = true)]
    files: Vec<String>,

    #[arg(short, long)]
    output: String,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let mut sources: Vec<(String, String)> = Vec::with_capacity(cli.files.len());
    let mut read_failed = false;
    for filename in &cli.files {
        match std::fs::read_to_string(filename) {
            Ok(content) => sources.push((filename.clone(), content)),
            Err(err) => {
                eprintln!("{filename}: {err}");
                read_failed = true;
            }
        }
    }
    if read_failed {
        return ExitCode::FAILURE;
    }

    let hex = match assemble(&sources) {
        Ok(v) => v.hex,
        Err(diagnostics) => {
            for d in diagnostics {
                match d {
                    Diagnostic::Report(report) => eprint!("{report}"),
                    Diagnostic::Error(err) => eprintln!("{err}"),
                }
            }
            return ExitCode::FAILURE;
        }
    };

    let mut out_file = match File::create(&cli.output) {
        Ok(file) => BufWriter::new(file),
        Err(err) => {
            eprintln!("{}: {err}", cli.output);
            return ExitCode::from(64);
        }
    };

    if let Err(err) = out_file
        .write_all(hex.as_bytes())
        .and_then(|_| out_file.flush())
    {
        eprintln!("{}: {err}", cli.output);
        return ExitCode::from(64);
    }

    ExitCode::SUCCESS
}
