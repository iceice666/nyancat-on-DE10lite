use isa::{Instruction, Opcode};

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
                    while pc < *addr {
                        program.push_str(&format!("{:08x}\n", Instruction::Halt.encode()));
                        pc += 4;
                    }
                }
                asm::Statement::Inst { op, args } => {
                    let opcode = Opcode::from_name(op);
                    match opcode {
                        None => match Instruction::from_alias(op) {
                            Some(inst) => {
                                program.push_str(&format!("{:08x}\n", inst.encode()));
                                pc += 4;
                            }
                            None => {
                                errors.push(AsmError {
                                    file: filename.clone(),
                                    line: *lineno,
                                    kind: crate::error::ErrorKind::UnknownOpcode {
                                        opcode: op.clone(),
                                    },
                                });
                            }
                        },
                        Some(opcode) => {
                            let inst: Instruction = match inst_builder(opcode, args.as_slice()) {
                                Ok(v) => v,
                                Err(kind) => {
                                    let err = AsmError {
                                        file: filename.clone(),
                                        line: *lineno,
                                        kind,
                                    };
                                    errors.push(err);
                                    continue;
                                }
                            };
                            program.push_str(&format!("{:08x}\n", inst.encode()));
                            pc += 4;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    if errors.is_empty() {
        Ok(program)
    } else {
        Err(errors)
    }
}

fn inst_builder(opcode: Opcode, operands: &[Operand]) -> Result<Instruction, ErrorKind> {
    match opcode {
        Opcode::Nop if operands.is_empty() => Ok(Instruction::Nop),
        Opcode::Halt if operands.is_empty() => Ok(Instruction::Halt),
        Opcode::Trap => todo!(),
        Opcode::Iret => todo!(),
        Opcode::Rdreg => todo!(),
        Opcode::Wrreg => todo!(),
        Opcode::In => todo!(),
        Opcode::Out => todo!(),
        Opcode::Pushi => todo!(),
        Opcode::Pushraw => todo!(),
        Opcode::Pushspecial => todo!(),
        Opcode::Pushcode => todo!(),
        Opcode::Dup => todo!(),
        Opcode::Drop => todo!(),
        Opcode::Swap => todo!(),
        Opcode::Over => todo!(),
        Opcode::Rot => todo!(),
        Opcode::Pick => todo!(),
        Opcode::Pushptr => todo!(),
        Opcode::Radd => todo!(),
        Opcode::Rsub => todo!(),
        Opcode::Rand => todo!(),
        Opcode::Ror => todo!(),
        Opcode::Rxor => todo!(),
        Opcode::Rnot => todo!(),
        Opcode::Rshl => todo!(),
        Opcode::Rshr => todo!(),
        Opcode::Rsar => todo!(),
        Opcode::Req => todo!(),
        Opcode::Rult => todo!(),
        Opcode::Rslt => todo!(),
        Opcode::Jmp => todo!(),
        Opcode::JmpStar => todo!(),
        Opcode::Brnil => todo!(),
        Opcode::Brtrue => todo!(),
        Opcode::Call => todo!(),
        Opcode::Callc => todo!(),
        Opcode::Ret => todo!(),
        Opcode::Tailcall => todo!(),
        Opcode::Tailcallc => todo!(),
        Opcode::Load8 => todo!(),
        Opcode::Load16 => todo!(),
        Opcode::Load32 => todo!(),
        Opcode::Store8 => todo!(),
        Opcode::Store16 => todo!(),
        Opcode::Store32 => todo!(),
        Opcode::LoadAbs => todo!(),
        Opcode::StoreAbs => todo!(),
        Opcode::Cons => todo!(),
        Opcode::Car => todo!(),
        Opcode::Cdr => todo!(),
        Opcode::Rplaca => todo!(),
        Opcode::Rplacd => todo!(),
        Opcode::Alloc => todo!(),
        Opcode::Allocv => todo!(),
        Opcode::Objref => todo!(),
        Opcode::Objset => todo!(),
        Opcode::Objlen => todo!(),
        Opcode::Objtype => todo!(),
        Opcode::Enter => todo!(),
        Opcode::Ldarg => todo!(),
        Opcode::Starg => todo!(),
        Opcode::Ldlocal => todo!(),
        Opcode::Stlocal => todo!(),
        Opcode::Ldenv => todo!(),
        Opcode::Stenv => todo!(),
        Opcode::Makeenv => todo!(),
        Opcode::Makeclosure => todo!(),
        Opcode::Closureenv => todo!(),
        Opcode::Closurecode => todo!(),
        Opcode::Ldglobal => todo!(),
        Opcode::Stglobal => todo!(),
        Opcode::Argc => todo!(),
        Opcode::Argref => todo!(),
        Opcode::Fxadd => todo!(),
        Opcode::Fxsub => todo!(),
        Opcode::Fxeq => todo!(),
        Opcode::Fxlt => todo!(),
        Opcode::Fxmul => todo!(),
        Opcode::Fxdiv => todo!(),
        Opcode::Fxmod => todo!(),
        Opcode::Fxneg => todo!(),
        Opcode::Fxle => todo!(),
        Opcode::Fxgt => todo!(),
        Opcode::Fxge => todo!(),
        Opcode::Rawfix => todo!(),
        Opcode::Codeaddr => todo!(),
        Opcode::Fixraw => todo!(),
        Opcode::Eq => todo!(),
        Opcode::Tagof => todo!(),
        Opcode::Ptraddr => todo!(),
        Opcode::Settag => todo!(),
        Opcode::Tagp => todo!(),

        _ => Err(ErrorKind::InvalidOperandsCount {
            count: operands.len(),
        }),
    }
}
