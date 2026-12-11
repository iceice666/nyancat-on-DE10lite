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

    let mut units = Vec::with_capacity(sources.len());
    let mut has_syntax_error = false;

    for (filename, content) in &sources {
        let (lines, errors) = parser::asm::parse(content);

        if errors.is_empty() {
            units.push((filename.clone(), lines));
            continue;
        }

        has_syntax_error = true;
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

            Report::build(ReportKind::Error, (filename, span.clone()))
                .with_message(title)
                .with_label(
                    Label::new((filename, span))
                        .with_message(label)
                        .with_color(Color::Red),
                )
                .finish()
                .eprint((filename, Source::from(content)))
                .unwrap();
        }
    }
    if has_syntax_error {
        return ExitCode::FAILURE;
    }

    let (ctx, errors) = parser::pass1(&units);
    if !errors.is_empty() {
        errors.iter().for_each(|err| eprintln!("{err}"));
        return ExitCode::FAILURE;
    }

    let hex = match parser::pass2(&units, ctx) {
        Ok(v) => v,
        Err(errs) => {
            errs.iter().for_each(|err| eprintln!("{err}"));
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
