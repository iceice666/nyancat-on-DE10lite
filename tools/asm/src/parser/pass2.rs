use isa::{Accept, Cause, Instruction, Opcode, Otype, Special, Sysreg, Tag};

use crate::{
    error::{AsmError, ErrorKind},
    parser::asm::{Line, Operand},
};

use super::{Ctx, asm};

pub fn pass2(filename: String, lines: &[Line], ctx: Ctx) -> Result<String, Vec<AsmError>> {
    let mut errors = Vec::new();
    let mut program = String::new();
    let mut pc = 0;

    for Line {
        lineno,
        labels,
        stat,
    } in lines
    {
        if let Some(stat) = stat {
            match stat {
                asm::Statement::Org { addr } => {
                    pc = fill_hole(&mut program, pc, *addr);
                }
                asm::Statement::Inst { op, args } => match encode_inst(op, args, &ctx) {
                    Ok(inst) => {
                        emit(&mut program, inst);
                        pc += 4;
                    }
                    Err(kind) => {
                        errors.push(AsmError {
                            file: filename.clone(),
                            line: *lineno,
                            kind,
                        });
                    }
                },
                asm::Statement::Equ { .. } => {}
                asm::Statement::Word { values } => {
                    for v in values {
                        let encoded = {
                            match v {
                                Operand::Symbol(ident) => {
                                    let equ = ctx.consts.get(ident).map(|v| &v[0].1);
                                    let label = ctx.labels.get(ident).map(|v| v[0].1);

                                    match (equ, label) {
                                        (Some(_), Some(_)) => {
                                            let kind = ErrorKind::AmbiguousName {
                                                name: ident.to_string(),
                                            };
                                            errors.push(AsmError {
                                                file: filename.clone(),
                                                line: *lineno,
                                                kind,
                                            });
                                            continue;
                                        }
                                        (Some(v), None) => *v,
                                        (None, Some(lbl)) => lbl as i64,
                                        (None, None) => {
                                            let kind = ErrorKind::UndefinedLabel {
                                                name: ident.to_string(),
                                            };
                                            errors.push(AsmError {
                                                file: filename.clone(),
                                                line: *lineno,
                                                kind,
                                            });
                                            continue;
                                        }
                                    }
                                }
                                Operand::Number(num) => *num,
                            }
                        };
                        if !(-0x80000000..=0xFFFFFFFF).contains(&encoded) {
                            let kind = ErrorKind::WordOutOfRange { value: encoded };
                            errors.push(AsmError {
                                file: filename.clone(),
                                line: *lineno,
                                kind,
                            });
                        }
                        program.push_str(&format!("{:08x}\n", encoded as u32));
                        pc += 4;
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
    program.push_str(&format!("{:08x}\n", inst.encode()));
}

/// The instruction that the name `op` and its operands give: an opcode name,
/// then an alias name, else an unknown instruction.
fn encode_inst(op: &str, args: &[Operand], ctx: &Ctx) -> Result<Instruction, ErrorKind> {
    let op = &op.to_lowercase();
    match Opcode::from_name(op) {
        None => match Instruction::from_alias(op) {
            Some(inst) => Ok(inst),
            None => Err(ErrorKind::UnknownOpcode {
                opcode: op.to_string(),
            }),
        },
        Some(opcode) => inst_builder(opcode, args, ctx),
    }
}

fn inst_builder(opcode: Opcode, operands: &[Operand], ctx: &Ctx) -> Result<Instruction, ErrorKind> {
    if opcode.operands().len() != operands.len() {
        return Err(ErrorKind::InvalidOperandsCount {
            actual: operands.len(),
            expected: opcode.operands().len(),
        });
    }

    for (expected, actual) in opcode.operands().iter().zip(operands.iter()) {
        match (expected.kind, actual) {
            (isa::OperandKind::Field(field_group), Operand::Symbol(ident)) => match field_group {
                isa::FieldGroup::Tag => {
                    if let Err(tag) = Tag::try_from(ident.to_string()) {
                        return Err(ErrorKind::UnknownFieldName {
                            name: tag,
                            group: field_group,
                        });
                    }
                }
                isa::FieldGroup::Special => {
                    if let Err(special) = Special::try_from(ident.to_string()) {
                        return Err(ErrorKind::UnknownFieldName {
                            name: special,
                            group: field_group,
                        });
                    }
                }
                isa::FieldGroup::Otype => {
                    if let Err(otype) = Otype::try_from(ident.to_string()) {
                        return Err(ErrorKind::UnknownFieldName {
                            name: otype,
                            group: field_group,
                        });
                    }
                }
                isa::FieldGroup::Sysreg => {
                    if let Err(sysreg) = Sysreg::try_from(ident.to_string()) {
                        return Err(ErrorKind::UnknownFieldName {
                            name: sysreg,
                            group: field_group,
                        });
                    }
                }
                isa::FieldGroup::Cause => {
                    if let Err(cause) = Cause::try_from(ident.to_string()) {
                        return Err(ErrorKind::UnknownFieldName {
                            name: cause,
                            group: field_group,
                        });
                    }
                }
            },
            (isa::OperandKind::Field(field_group), Operand::Number(num)) => {
                return Err(ErrorKind::NumberNotAllowed {
                    value: *num,
                    group: field_group,
                });
            }
            /////////////////////////////////////////////////////////////////
            // number + number
            (
                isa::OperandKind::Number {
                    ty,
                    accepts: [Accept::Immediate],
                },
                Operand::Number(num),
            ) => {
                if !match ty {
                    isa::NumberType::U8 => 0..=u8::MAX as i64,
                    isa::NumberType::U16 => 0..=u16::MAX as i64,
                    isa::NumberType::S16 => i16::MIN as i64..=i16::MAX as i64,
                }
                .contains(num)
                {
                    return Err(ErrorKind::OutOfRange { value: *num, ty });
                }
            }
            // number & label + number
            (
                isa::OperandKind::Number {
                    ty,
                    accepts: [Accept::Immediate, Accept::Label] | [Accept::Label, Accept::Immediate],
                },
                Operand::Number(num),
            ) => {
                if !match ty {
                    isa::NumberType::U8 => 0..=u8::MAX as i64,
                    isa::NumberType::U16 => 0..=u16::MAX as i64,
                    isa::NumberType::S16 => i16::MIN as i64..=i16::MAX as i64,
                }
                .contains(num)
                {
                    return Err(ErrorKind::OutOfRange { value: *num, ty });
                }
            }
            // number + symbol
            (
                isa::OperandKind::Number {
                    ty,
                    accepts: [Accept::Immediate],
                },
                Operand::Symbol(ident),
            ) => {
                let num = {
                    let equ = ctx.consts.get(ident).map(|v| &v[0].1);
                    let label = ctx.labels.get(ident).map(|v| v[0].1);

                    match (equ, label) {
                        (Some(v), _) => v,
                        (None, Some(lbl)) => {
                            return Err(ErrorKind::LabelNotAllowed {
                                name: ident.to_string(),
                            });
                        }
                        (None, None) => {
                            return Err(ErrorKind::UndefinedEqu {
                                name: ident.to_string(),
                            });
                        }
                    }
                };

                if !match ty {
                    isa::NumberType::U8 => 0..=u8::MAX as i64,
                    isa::NumberType::U16 => 0..=u16::MAX as i64,
                    isa::NumberType::S16 => i16::MIN as i64..=i16::MAX as i64,
                }
                .contains(num)
                {
                    return Err(ErrorKind::OutOfRange { value: *num, ty });
                }
            }
            // number & label + symbol
            (
                isa::OperandKind::Number {
                    ty,
                    accepts: [Accept::Immediate, Accept::Label] | [Accept::Label, Accept::Immediate],
                },
                Operand::Symbol(ident),
            ) => {
                let num = {
                    let equ = ctx.consts.get(ident).map(|v| &v[0].1);
                    let label = ctx.labels.get(ident).map(|v| v[0].1);

                    match (equ, label) {
                        (Some(_), Some(_)) => {
                            return Err(ErrorKind::AmbiguousName {
                                name: ident.to_string(),
                            });
                        }
                        (Some(v), None) => *v,
                        (None, Some(lbl)) => lbl as i64,
                        (None, None) => {
                            return Err(ErrorKind::UndefinedLabel {
                                name: ident.to_string(),
                            });
                        }
                    }
                };

                if !match ty {
                    isa::NumberType::U8 => 0..=u8::MAX as i64,
                    isa::NumberType::U16 => 0..=u16::MAX as i64,
                    isa::NumberType::S16 => i16::MIN as i64..=i16::MAX as i64,
                }
                .contains(&num)
                {
                    return Err(ErrorKind::OutOfRange { value: num, ty });
                }
            }

            _ => unreachable!("More combination?"),
        }
    }

    match opcode {
        Opcode::Nop => Ok(Instruction::Nop),
        Opcode::Halt => Ok(Instruction::Halt),
        Opcode::Trap => {
            let Operand::Symbol(cause) = &operands[0] else {
                unreachable!()
            };
            Ok(Instruction::Trap(cause.to_string().try_into().unwrap()))
        }
        Opcode::Iret => Ok(Instruction::Iret),
        Opcode::Rdreg => {
            let Operand::Symbol(reg) = &operands[0] else {
                unreachable!()
            };
            Ok(Instruction::Rdreg(reg.to_string().try_into().unwrap()))
        }
        Opcode::Wrreg => {
            let Operand::Symbol(reg) = &operands[0] else {
                unreachable!()
            };
            Ok(Instruction::Wrreg(reg.to_string().try_into().unwrap()))
        }
        Opcode::In => Ok(Instruction::In),
        Opcode::Out => Ok(Instruction::Out),
        Opcode::Pushi => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Pushi(num as i16))
        }
        Opcode::Pushraw => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Pushraw(num as u16))
        }
        Opcode::Pushspecial => {
            let Operand::Symbol(special) = &operands[0] else {
                unreachable!()
            };
            Ok(Instruction::Pushspecial(
                special.to_string().try_into().unwrap(),
            ))
        }
        Opcode::Pushcode => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Pushcode(num as u16))
        }
        Opcode::Dup => Ok(Instruction::Dup),
        Opcode::Drop => Ok(Instruction::Drop),
        Opcode::Swap => Ok(Instruction::Swap),
        Opcode::Over => Ok(Instruction::Over),
        Opcode::Rot => Ok(Instruction::Rot),
        Opcode::Pick => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };

            Ok(Instruction::Pick(num as u8))
        }
        Opcode::Pushptr => {
            let tag = {
                let Operand::Symbol(reg) = &operands[0] else {
                    unreachable!()
                };
                reg.to_string().try_into().unwrap()
            };
            let addr = {
                match &operands[1] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            } as u16;

            Ok(Instruction::Pushptr { tag, addr })
        }
        Opcode::Radd => Ok(Instruction::Radd),
        Opcode::Rsub => Ok(Instruction::Rsub),
        Opcode::Rand => Ok(Instruction::Rand),
        Opcode::Ror => Ok(Instruction::Ror),
        Opcode::Rxor => Ok(Instruction::Rxor),
        Opcode::Rnot => Ok(Instruction::Rnot),
        Opcode::Rshl => Ok(Instruction::Rshl),
        Opcode::Rshr => Ok(Instruction::Rshr),
        Opcode::Rsar => Ok(Instruction::Rsar),
        Opcode::Req => Ok(Instruction::Req),
        Opcode::Rult => Ok(Instruction::Rult),
        Opcode::Rslt => Ok(Instruction::Rslt),
        Opcode::Jmp => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Jmp(num as u16))
        }
        Opcode::JmpStar => Ok(Instruction::JmpStar),
        Opcode::Brnil => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Brnil(num as u16))
        }
        Opcode::Brtrue => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Brtrue(num as u16))
        }
        Opcode::Call => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };

            let c = match &operands[1] {
                Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap() as u8,
                Operand::Number(c) => *c as u8,
            };
            Ok(Instruction::Call {
                target: num as u16,
                argc: c,
            })
        }
        Opcode::Callc => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Callc { argc: num as u8 })
        }
        Opcode::Ret => Ok(Instruction::Ret),
        Opcode::Tailcall => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };

            let c = match &operands[1] {
                Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap() as u8,
                Operand::Number(c) => *c as u8,
            };
            Ok(Instruction::Tailcall {
                target: num as u16,
                argc: c,
            })
        }
        Opcode::Tailcallc => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Tailcallc { argc: num as u8 })
        }
        Opcode::Load8 => Ok(Instruction::Load8),
        Opcode::Load16 => Ok(Instruction::Load16),
        Opcode::Load32 => Ok(Instruction::Load32),
        Opcode::Store8 => Ok(Instruction::Store8),
        Opcode::Store16 => Ok(Instruction::Store16),
        Opcode::Store32 => Ok(Instruction::Store32),
        Opcode::LoadAbs => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::LoadAbs(num as u16))
        }
        Opcode::StoreAbs => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::StoreAbs(num as u16))
        }
        Opcode::Cons => Ok(Instruction::Cons),
        Opcode::Car => Ok(Instruction::Car),
        Opcode::Cdr => Ok(Instruction::Cdr),
        Opcode::Rplaca => Ok(Instruction::Rplaca),
        Opcode::Rplacd => Ok(Instruction::Rplacd),
        Opcode::Alloc => {
            let otype = {
                let Operand::Symbol(reg) = &operands[0] else {
                    unreachable!()
                };
                reg.to_string().try_into().unwrap()
            };
            let len = {
                match &operands[1] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            } as u16;

            Ok(Instruction::Alloc { otype, len })
        }
        Opcode::Allocv => {
            let Operand::Symbol(otype) = &operands[0] else {
                unreachable!()
            };
            Ok(Instruction::Allocv(otype.to_string().try_into().unwrap()))
        }
        Opcode::Objref => Ok(Instruction::Objref),
        Opcode::Objset => Ok(Instruction::Objset),
        Opcode::Objlen => Ok(Instruction::Objlen),
        Opcode::Objtype => Ok(Instruction::Objtype),
        Opcode::Enter => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Enter(num as u8))
        }
        Opcode::Ldarg => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Ldarg(num as u8))
        }
        Opcode::Starg => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Starg(num as u8))
        }
        Opcode::Ldlocal => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Ldlocal(num as u8))
        }
        Opcode::Stlocal => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Stlocal(num as u8))
        }
        Opcode::Ldenv => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Ldenv(num as u8))
        }
        Opcode::Stenv => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Stenv(num as u8))
        }
        Opcode::Makeenv => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Makeenv(num as u8))
        }
        Opcode::Makeclosure => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => {
                        ctx.consts.get(ident).map(|i| i[0].1).unwrap_or_else(|| {
                            ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()
                        })
                    }
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Makeclosure(num as u16))
        }
        Opcode::Closureenv => Ok(Instruction::Closureenv),
        Opcode::Closurecode => Ok(Instruction::Closurecode),
        Opcode::Ldglobal => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Ldglobal(num as u16))
        }
        Opcode::Stglobal => {
            let num = {
                match &operands[0] {
                    Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
                    Operand::Number(num) => *num,
                }
            };
            Ok(Instruction::Stglobal(num as u16))
        }
        Opcode::Argc => Ok(Instruction::Argc),
        Opcode::Argref => Ok(Instruction::Argref),
        Opcode::Fxadd => Ok(Instruction::Fxadd),
        Opcode::Fxsub => Ok(Instruction::Fxsub),
        Opcode::Fxeq => Ok(Instruction::Fxeq),
        Opcode::Fxlt => Ok(Instruction::Fxlt),
        Opcode::Fxmul => Ok(Instruction::Fxmul),
        Opcode::Fxdiv => Ok(Instruction::Fxdiv),
        Opcode::Fxmod => Ok(Instruction::Fxmod),
        Opcode::Fxneg => Ok(Instruction::Fxneg),
        Opcode::Fxle => Ok(Instruction::Fxle),
        Opcode::Fxgt => Ok(Instruction::Fxgt),
        Opcode::Fxge => Ok(Instruction::Fxge),
        Opcode::Rawfix => Ok(Instruction::Rawfix),
        Opcode::Codeaddr => Ok(Instruction::Codeaddr),
        Opcode::Fixraw => Ok(Instruction::Fixraw),
        Opcode::Eq => Ok(Instruction::Eq),
        Opcode::Tagof => Ok(Instruction::Tagof),
        Opcode::Ptraddr => Ok(Instruction::Ptraddr),
        Opcode::Settag => {
            let Operand::Symbol(tag) = &operands[0] else {
                unreachable!()
            };
            Ok(Instruction::Settag(tag.to_string().try_into().unwrap()))
        }
        Opcode::Tagp => {
            let Operand::Symbol(tag) = &operands[0] else {
                unreachable!()
            };
            Ok(Instruction::Tagp(tag.to_string().try_into().unwrap()))
        }
    }
}
