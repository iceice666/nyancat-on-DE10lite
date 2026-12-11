use crate::{
    error::{AsmError, ErrorKind},
    parser::asm::Line,
};

use super::{Ctx, asm};

pub fn pass1(filename: String, lines: &[Line]) -> (Ctx, Vec<AsmError>) {
    let mut ctx = Ctx::default();
    let mut errors = Vec::new();
    let mut pc = 0;

    for Line {
        lineno,
        labels,
        stat,
    } in lines
    {
        record_labels(&mut ctx, labels, *lineno, pc);

        if let Some(stat) = stat {
            pc = place_statement(&mut ctx, &mut errors, &filename, *lineno, stat, pc);
        }
    }
    check_duplicates(&ctx, &filename, &mut errors);

    (ctx, errors)
}

/// Records each label of one line at the address `pc`.
fn record_labels(ctx: &mut Ctx, labels: &[String], lineno: usize, pc: u32) {
    for label in labels {
        let entry = ctx.labels.entry(label.into());
        entry.or_default().push((lineno, pc));
    }
}

/// Handles the statement of one line and gives the address after it.
fn place_statement(
    ctx: &mut Ctx,
    errors: &mut Vec<AsmError>,
    filename: &str,
    lineno: usize,
    stat: &asm::Statement,
    pc: u32,
) -> u32 {
    match stat {
        asm::Statement::Equ { ident, value } => {
            let entry = ctx.consts.entry(ident.into());
            entry.or_default().push((lineno, *value));
            pc
        }
        asm::Statement::Org { addr } if !addr.is_multiple_of(4) => {
            errors.push(AsmError {
                file: filename.to_string(),
                line: lineno,
                kind: ErrorKind::MisalignedAddress {
                    addr: *addr as usize,
                },
            });
            pc
        }
        asm::Statement::Org { addr } => {
            if *addr < pc {
                errors.push(AsmError {
                    file: filename.to_string(),
                    line: lineno,
                    kind: ErrorKind::OrgGoingBackward { addr: *addr, pc },
                });
                pc
            } else {
                *addr
            }
        }
        asm::Statement::Word { values } => pc + 4 * values.len() as u32,
        asm::Statement::Inst { .. } => pc + 4,
    }
}

/// Checks for symbol collisions: one error for each name defined more than once,
/// first the .equ names, then the labels.
fn check_duplicates(ctx: &Ctx, filename: &str, errors: &mut Vec<AsmError>) {
    for (k, v) in &ctx.consts {
        if v.len() > 1 {
            let lines: Vec<usize> = v.iter().map(|v| v.0).collect();
            errors.push(duplicate_error(filename, k, &lines));
        }
    }
    for (k, v) in &ctx.labels {
        if v.len() > 1 {
            let lines: Vec<usize> = v.iter().map(|v| v.0).collect();
            errors.push(duplicate_error(filename, k, &lines));
        }
    }
}

/// The error at the first line in `lines`; the message lists the others.
fn duplicate_error(filename: &str, name: &str, lines: &[usize]) -> AsmError {
    AsmError {
        file: filename.to_string(),
        line: lines[0],
        kind: ErrorKind::SymbolCollision {
            name: name.into(),
            places: lines[1..]
                .iter()
                .map(|line| format!("{filename}:{line}"))
                .collect::<Vec<String>>()
                .join(", "),
        },
    }
}
