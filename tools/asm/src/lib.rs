//! The assembler as a library: parse, pass1 and pass2 over the source files,
//! moved out of main.rs so that other tools (the IDE in tools/ide) assemble
//! with the same code. main.rs reads the files, calls `assemble` and prints
//! what it returns.

pub mod error;
pub mod parser;

use std::collections::HashMap;

use ariadne::{Color, Label, Report, ReportKind, Source};
use chumsky::error::RichReason;

use error::AsmError;

/// One error message of `assemble`.
pub enum Diagnostic {
    /// A syntax error, drawn by ariadne. main.rs prints it as it is.
    Report(String),
    /// An error of pass1 or pass2. main.rs prints it on one line.
    Error(AsmError),
}

/// What `assemble` gives when there is no error.
pub struct Assembled {
    /// The .hex output.
    pub hex: String,
    /// The labels pass1 found: name -> (line number, address) of each place
    /// it is defined. Only the first is valid.
    pub labels: HashMap<String, Vec<(usize, u32)>>,
}

/// Assembles `sources`, a list of (file name, content), into one program.
/// On errors, gives every error of the first stage that has any: syntax
/// errors of all files, then pass1, then pass2.
pub fn assemble(sources: &[(String, String)]) -> Result<Assembled, Vec<Diagnostic>> {
    let mut units = Vec::with_capacity(sources.len());
    let mut has_syntax_error = false;
    let mut diagnostics = Vec::new();

    for (filename, content) in sources {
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

            let mut report = Vec::new();
            Report::build(ReportKind::Error, (filename, span.clone()))
                .with_message(title)
                .with_label(
                    Label::new((filename, span))
                        .with_message(label)
                        .with_color(Color::Red),
                )
                .finish()
                .write((filename, Source::from(content)), &mut report)
                .unwrap();
            diagnostics.push(Diagnostic::Report(
                String::from_utf8(report).expect("ariadne writes UTF-8"),
            ));
        }
    }
    if has_syntax_error {
        return Err(diagnostics);
    }

    let (ctx, errors) = parser::pass1(&units);
    if !errors.is_empty() {
        return Err(errors.into_iter().map(Diagnostic::Error).collect());
    }

    let labels = ctx.labels.clone();
    let hex = match parser::pass2(&units, ctx) {
        Ok(v) => v,
        Err(errs) => return Err(errs.into_iter().map(Diagnostic::Error).collect()),
    };

    Ok(Assembled { hex, labels })
}
