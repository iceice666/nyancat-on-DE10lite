//! Pass 2, second half: the `Instruction` of an opcode whose operands
//! `check_operands` has already checked.

use isa::{Instruction, Opcode};

use crate::{
    error::ErrorKind,
    parser::{Ctx, asm::Operand},
};

/// The instruction of `opcode` with these operands. The operands must have
/// passed `check_operands`: the lookups below unwrap.
pub(super) fn build(
    opcode: Opcode,
    operands: &[Operand],
    ctx: &Ctx,
) -> Result<Instruction, ErrorKind> {
    match opcode {
        Opcode::Nop => Ok(Instruction::Nop),
        Opcode::Halt => Ok(Instruction::Halt),
        Opcode::Trap => Ok(Instruction::Trap(field_name(&operands[0]))),
        Opcode::Iret => Ok(Instruction::Iret),
        Opcode::Rdreg => Ok(Instruction::Rdreg(field_name(&operands[0]))),
        Opcode::Wrreg => Ok(Instruction::Wrreg(field_name(&operands[0]))),
        Opcode::In => Ok(Instruction::In),
        Opcode::Out => Ok(Instruction::Out),
        Opcode::Pushi => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Pushi(num as i16))
        }
        Opcode::Pushraw => {
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::Pushraw(num as u16))
        }
        Opcode::Pushspecial => Ok(Instruction::Pushspecial(field_name(&operands[0]))),
        Opcode::Pushcode => {
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::Pushcode(num as u16))
        }
        Opcode::Dup => Ok(Instruction::Dup),
        Opcode::Drop => Ok(Instruction::Drop),
        Opcode::Swap => Ok(Instruction::Swap),
        Opcode::Over => Ok(Instruction::Over),
        Opcode::Rot => Ok(Instruction::Rot),
        Opcode::Pick => {
            let num = number_only(ctx, &operands[0]);

            Ok(Instruction::Pick(num as u8))
        }
        Opcode::Pushptr => {
            let tag = field_name(&operands[0]);
            let addr = number_or_label(ctx, &operands[1]) as u16;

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
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::Jmp(num as u16))
        }
        Opcode::JmpStar => Ok(Instruction::JmpStar),
        Opcode::Brnil => {
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::Brnil(num as u16))
        }
        Opcode::Brtrue => {
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::Brtrue(num as u16))
        }
        Opcode::Call => {
            let num = number_or_label(ctx, &operands[0]);

            let c = number_only(ctx, &operands[1]) as u8;
            Ok(Instruction::Call {
                target: num as u16,
                argc: c,
            })
        }
        Opcode::Callc => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Callc { argc: num as u8 })
        }
        Opcode::Ret => Ok(Instruction::Ret),
        Opcode::Tailcall => {
            let num = number_or_label(ctx, &operands[0]);

            let c = number_only(ctx, &operands[1]) as u8;
            Ok(Instruction::Tailcall {
                target: num as u16,
                argc: c,
            })
        }
        Opcode::Tailcallc => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Tailcallc { argc: num as u8 })
        }
        Opcode::Load8 => Ok(Instruction::Load8),
        Opcode::Load16 => Ok(Instruction::Load16),
        Opcode::Load32 => Ok(Instruction::Load32),
        Opcode::Store8 => Ok(Instruction::Store8),
        Opcode::Store16 => Ok(Instruction::Store16),
        Opcode::Store32 => Ok(Instruction::Store32),
        Opcode::LoadAbs => {
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::LoadAbs(num as u16))
        }
        Opcode::StoreAbs => {
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::StoreAbs(num as u16))
        }
        Opcode::Cons => Ok(Instruction::Cons),
        Opcode::Car => Ok(Instruction::Car),
        Opcode::Cdr => Ok(Instruction::Cdr),
        Opcode::Rplaca => Ok(Instruction::Rplaca),
        Opcode::Rplacd => Ok(Instruction::Rplacd),
        Opcode::Alloc => {
            let otype = field_name(&operands[0]);
            let len = number_only(ctx, &operands[1]) as u16;

            Ok(Instruction::Alloc { otype, len })
        }
        Opcode::Allocv => Ok(Instruction::Allocv(field_name(&operands[0]))),
        Opcode::Objref => Ok(Instruction::Objref),
        Opcode::Objset => Ok(Instruction::Objset),
        Opcode::Objlen => Ok(Instruction::Objlen),
        Opcode::Objtype => Ok(Instruction::Objtype),
        Opcode::Enter => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Enter(num as u8))
        }
        Opcode::Ldarg => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Ldarg(num as u8))
        }
        Opcode::Starg => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Starg(num as u8))
        }
        Opcode::Ldlocal => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Ldlocal(num as u8))
        }
        Opcode::Stlocal => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Stlocal(num as u8))
        }
        Opcode::Ldenv => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Ldenv(num as u8))
        }
        Opcode::Stenv => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Stenv(num as u8))
        }
        Opcode::Makeenv => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Makeenv(num as u8))
        }
        Opcode::Makeclosure => {
            let num = number_or_label(ctx, &operands[0]);
            Ok(Instruction::Makeclosure(num as u16))
        }
        Opcode::Closureenv => Ok(Instruction::Closureenv),
        Opcode::Closurecode => Ok(Instruction::Closurecode),
        Opcode::Ldglobal => {
            let num = number_only(ctx, &operands[0]);
            Ok(Instruction::Ldglobal(num as u16))
        }
        Opcode::Stglobal => {
            let num = number_only(ctx, &operands[0]);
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
        Opcode::Settag => Ok(Instruction::Settag(field_name(&operands[0]))),
        Opcode::Tagp => Ok(Instruction::Tagp(field_name(&operands[0]))),
    }
}

/// The value of an operand that takes only numbers: the number, or the
/// value of its `.equ`.
fn number_only(ctx: &Ctx, operand: &Operand) -> i64 {
    match operand {
        Operand::Symbol(ident) => ctx.consts.get(ident).map(|i| i[0].1).unwrap(),
        Operand::Number(num) => *num,
    }
}

/// The value of an operand that takes numbers and labels: the number, the
/// value of its `.equ`, or else the address of its label.
fn number_or_label(ctx: &Ctx, operand: &Operand) -> i64 {
    match operand {
        Operand::Symbol(ident) => ctx
            .consts
            .get(ident)
            .map(|i| i[0].1)
            .unwrap_or_else(|| ctx.labels.get(ident).map(|i| i[0].1 as i64).unwrap()),
        Operand::Number(num) => *num,
    }
}

/// The value of a name operand (`Tag`, `Sysreg`, ...), from its name.
fn field_name<T: TryFrom<String, Error = String>>(operand: &Operand) -> T {
    let Operand::Symbol(name) = operand else {
        unreachable!()
    };
    name.to_string().try_into().unwrap()
}
