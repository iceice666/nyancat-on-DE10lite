use crate::{error::AsmError, parser::asm::Line};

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
        for label in labels {
            let entry = ctx.labels.entry(label.into());
            entry.or_default().push((*lineno, pc));
        }

        if let Some(stat) = stat {
            match stat {
                asm::Statement::Equ { ident, value } => {
                    let entry = ctx.consts.entry(ident.into());
                    entry.or_default().push((*lineno, value.clone()));
                }
                asm::Statement::Org { addr } if !addr.is_multiple_of(4) => {
                    errors.push(AsmError {
                        file: filename.clone(),
                        line: *lineno,
                        kind: crate::error::ErrorKind::MisalignedAddress {
                            addr: *addr as usize,
                        },
                    });
                }
                asm::Statement::Org { addr } => {
                    if *addr < pc {
                        errors.push(AsmError {
                            file: filename.clone(),
                            line: *lineno,
                            kind: crate::error::ErrorKind::OrgGoingBackward { addr: *addr, pc },
                        });
                    } else {
                        pc = *addr;
                    }
                }
                asm::Statement::Inst { .. } => {
                    pc += 4;
                }
            }
        }
    }
    // Check symbol collusion
    for (k, v) in &ctx.consts {
        if v.len() > 1 {
            errors.push(AsmError {
                file: filename.clone(),
                line: v[0].0,
                kind: crate::error::ErrorKind::SymbolCollision {
                    name: k.into(),
                    places: v[1..v.len()]
                        .iter()
                        .map(|v| format!("{filename}:{}", v.0))
                        .collect::<Vec<String>>()
                        .join(", "),
                },
            });
        }
    }
    for (k, v) in &ctx.labels {
        if v.len() > 1 {
            errors.push(AsmError {
                file: filename.clone(),
                line: v[0].0,
                kind: crate::error::ErrorKind::SymbolCollision {
                    name: k.into(),
                    places: v[1..v.len()]
                        .iter()
                        .map(|&v| format!("{filename}:{}", v.0))
                        .collect::<Vec<String>>()
                        .join(", "),
                },
            });
        }
    }

    (ctx, errors)
}
