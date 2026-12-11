mod build;
mod check;

use isa::{Instruction, Opcode};

use crate::{
    error::{AsmError, ErrorKind},
    parser::{Line, Operand, Statement},
};

use super::{Ctx, Unit};

pub fn pass2(units: &[Unit], ctx: Ctx) -> Result<String, Vec<AsmError>> {
    let mut errors = Vec::new();
    let mut program = String::new();
    // Like pass1, the address goes on from the end of one file into the next.
    let mut pc = 0;

    for (filename, lines) in units {
        for Line {
            lineno,
            labels: _,
            stat,
        } in lines
        {
            let error_at = |kind| AsmError {
                file: filename.clone(),
                line: *lineno,
                kind,
            };
            let Some(stat) = stat else { continue };

            match stat {
                Statement::Org { addr } => {
                    pc = fill_hole(&mut program, pc, *addr);
                }
                Statement::Inst { op, args } => match encode_inst(op, args, &ctx) {
                    Ok(inst) => {
                        emit(&mut program, inst);
                        pc += 4;
                    }
                    Err(kind) => errors.push(error_at(kind)),
                },
                Statement::Equ { .. } => {}
                Statement::Word { values } => {
                    for kind in emit_words(&mut program, &mut pc, values, &ctx) {
                        errors.push(error_at(kind));
                    }
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(program)
    } else {
        Err(errors)
    }
}

/// Fills the words from `pc` up to `addr` with halt and gives the new address.
fn fill_hole(program: &mut String, mut pc: u32, addr: u32) -> u32 {
    while pc < addr {
        emit(program, Instruction::Halt);
        pc += 4;
    }
    pc
}

/// Writes one word of the .hex output.
fn emit(program: &mut String, inst: Instruction) {
    emit_word(program, inst.encode());
}

fn emit_word(program: &mut String, word: u32) {
    program.push_str(&format!("{word:08x}\n"));
}

/// The values of one `.word` line: each one is looked up like a number or
/// label operand and written as a 32-bit word. Gives the errors of the line.
/// A value whose name has an error is skipped and does not move `pc`.
fn emit_words(program: &mut String, pc: &mut u32, values: &[Operand], ctx: &Ctx) -> Vec<ErrorKind> {
    let mut errors = Vec::new();
    for v in values {
        let encoded = match v {
            Operand::Symbol(ident) => match check::lookup_number_or_label(ctx, ident) {
                Ok(value) => value,
                Err(kind) => {
                    errors.push(kind);
                    continue;
                }
            },
            Operand::Number(num) => *num,
        };
        if !(-0x80000000..=0xFFFFFFFF).contains(&encoded) {
            errors.push(ErrorKind::WordOutOfRange { value: encoded });
        }
        emit_word(program, encoded as u32);
        *pc += 4;
    }
    errors
}

/// The instruction that the name `op` and its operands give: an opcode name,
/// then an alias name, else an unknown instruction.
fn encode_inst(op: &str, args: &[Operand], ctx: &Ctx) -> Result<Instruction, ErrorKind> {
    let op = &op.to_lowercase();
    match Opcode::from_name(op) {
        None => match Instruction::from_alias(op) {
            Some(inst) => {
                if args.is_empty() {
                    Ok(inst)
                } else {
                    Err(ErrorKind::InvalidOperandsCount {
                        expected: 0,
                        actual: args.len(),
                    })
                }
            }
            None => Err(ErrorKind::UnknownOpcode {
                opcode: op.to_string(),
            }),
        },
        Some(opcode) => inst_builder(opcode, args, ctx),
    }
}

/// Checks the operand count and each operand, then builds the instruction.
fn inst_builder(opcode: Opcode, operands: &[Operand], ctx: &Ctx) -> Result<Instruction, ErrorKind> {
    if opcode.operands().len() != operands.len() {
        return Err(ErrorKind::InvalidOperandsCount {
            actual: operands.len(),
            expected: opcode.operands().len(),
        });
    }
    check::check_operands(opcode, operands, ctx)?;
    build::build(opcode, operands, ctx)
}
