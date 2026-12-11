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
                    pc = fill_hole(&mut program, pc, *addr);
                }
                asm::Statement::Inst { op, args } => match encode_inst(op, args) {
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
fn encode_inst(op: &str, args: &[Operand]) -> Result<Instruction, ErrorKind> {
    match Opcode::from_name(op) {
        None => match Instruction::from_alias(op) {
            Some(inst) => Ok(inst),
            None => Err(ErrorKind::UnknownOpcode {
                opcode: op.to_string(),
            }),
        },
        Some(opcode) => inst_builder(opcode, args),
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
