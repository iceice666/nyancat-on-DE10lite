mod error;
mod parser;

use ariadne::{Color, Label, Report, ReportKind, Source};
use chumsky::error::RichReason;
use std::{
    fs::File,
    io::{BufWriter, Write},
    process::ExitCode,
};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    file_path: String,

    #[arg(short, long)]
    output: String,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let filename = cli.file_path;
    let content = match std::fs::read_to_string(&filename) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };

    let output = String::new();

    let (lines, errors) = parser::asm::parse(&content);
    if !errors.is_empty() {
        for e in errors {
            let span = e.span().into_range();

            let (title, label) = match e.reason() {
                RichReason::ExpectedFound { .. } => {
                    let found = match e.found() {
                        Some(c) => format!("unexpected {c:?}"),
                        None => "unexpected end of input".to_string(),
                    };
                    let expected: Vec<String> = e
                        .expected()
                        .map(|p| p.to_string())
                        .filter(|s| s != "inline whitespace")
                        .collect();
                    (found, format!("expected {}", expected.join(", ")))
                }
                RichReason::Custom(msg) => ("invalid value".to_string(), msg.to_string()),
            };

            Report::build(ReportKind::Error, (&filename, span.clone()))
                .with_message(title)
                .with_label(
                    Label::new((&filename, span))
                        .with_message(label)
                        .with_color(Color::Red),
                )
                .finish()
                .eprint((&filename, Source::from(&content)))
                .unwrap();
        }
        return ExitCode::FAILURE;
    }

    let (ctx, errors) = parser::pass1(filename.clone(), lines.as_slice());
    if !errors.is_empty() {
        errors.iter().for_each(|err| {
            eprintln!("{err}");
        });
        return ExitCode::FAILURE;
    }

    let hex = match parser::pass2(filename, lines.as_slice(), ctx) {
        Ok(v) => v,
        Err(err) => {
            err.iter().for_each(|err| eprintln!("{err}"));
            return ExitCode::FAILURE;
        }
    };

    let mut out_file = match File::create(cli.output) {
        Ok(file) => BufWriter::new(file),
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::from(64);
        }
    };

    if let Err(err) = out_file.write_all(hex.as_bytes()) {
        eprintln!("{err}");
        return ExitCode::from(64);
    }
    if let Err(err) = out_file.flush() {
        eprintln!("{err}");
        return ExitCode::from(64);
    }

    ExitCode::SUCCESS
}
