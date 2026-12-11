use std::collections::HashMap;

use crate::{
    error::{AsmError, ErrorKind},
    parser::{Line, Statement, Unit},
};

use super::Ctx;

/// Where a name is defined: file name and line number.
type Place<'a> = (&'a str, usize);

/// Where each .equ name and each label is defined, over all files.
#[derive(Default)]
struct Places<'a> {
    consts: HashMap<&'a str, Vec<Place<'a>>>,
    labels: HashMap<&'a str, Vec<Place<'a>>>,
}

pub fn pass1(units: &[Unit]) -> (Ctx, Vec<AsmError>) {
    let mut ctx = Ctx::default();
    let mut places = Places::default();
    let mut errors = Vec::new();
    // The address goes on from the end of one file into the next file.
    let mut pc = 0;

    for (filename, lines) in units {
        for Line {
            lineno,
            labels,
            stat,
        } in lines
        {
            record_labels(&mut ctx, &mut places, filename, labels, *lineno, pc);

            if let Some(stat) = stat {
                pc = place_statement(
                    &mut ctx,
                    &mut places,
                    &mut errors,
                    filename,
                    *lineno,
                    stat,
                    pc,
                );
            }
        }
    }
    check_duplicates(&ctx, &places, &mut errors);

    (ctx, errors)
}

/// Records each label of one line at the address `pc`.
fn record_labels<'a>(
    ctx: &mut Ctx,
    places: &mut Places<'a>,
    filename: &'a str,
    labels: &'a [String],
    lineno: usize,
    pc: u32,
) {
    for label in labels {
        ctx.labels
            .entry(label.into())
            .or_default()
            .push((lineno, pc));
        places
            .labels
            .entry(label.as_str())
            .or_default()
            .push((filename, lineno));
    }
}

/// Handles the statement of one line and gives the address after it.
fn place_statement<'a>(
    ctx: &mut Ctx,
    places: &mut Places<'a>,
    errors: &mut Vec<AsmError>,
    filename: &'a str,
    lineno: usize,
    stat: &'a Statement,
    pc: u32,
) -> u32 {
    match stat {
        Statement::Equ { ident, value } => {
            ctx.consts
                .entry(ident.into())
                .or_default()
                .push((lineno, *value));
            places
                .consts
                .entry(ident.as_str())
                .or_default()
                .push((filename, lineno));
            pc
        }
        Statement::Org { addr } if !addr.is_multiple_of(4) => {
            errors.push(AsmError {
                file: filename.to_string(),
                line: lineno,
                kind: ErrorKind::MisalignedAddress {
                    addr: *addr as usize,
                },
            });
            pc
        }
        Statement::Org { addr } => {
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
        Statement::Word { values } => pc + 4 * values.len() as u32,
        Statement::Inst { .. } => pc + 4,
    }
}

/// Checks for symbol collisions over all files: one error for each name
/// defined more than once, first the .equ names, then the labels.
fn check_duplicates(ctx: &Ctx, places: &Places, errors: &mut Vec<AsmError>) {
    for (k, v) in &ctx.consts {
        if v.len() > 1 {
            errors.push(duplicate_error(k, &places.consts[k.as_str()]));
        }
    }
    for (k, v) in &ctx.labels {
        if v.len() > 1 {
            errors.push(duplicate_error(k, &places.labels[k.as_str()]));
        }
    }
}

/// The error at the first place in `places`; the message lists the others.
fn duplicate_error(name: &str, places: &[Place]) -> AsmError {
    let (file, line) = places[0];
    AsmError {
        file: file.to_string(),
        line,
        kind: ErrorKind::SymbolCollision {
            name: name.into(),
            places: places[1..]
                .iter()
                .map(|(f, l)| format!("{f}:{l}"))
                .collect::<Vec<_>>()
                .join(", "),
        },
    }
}
