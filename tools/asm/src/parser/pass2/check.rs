//! Pass 2, first half: each operand checked against its kind in the isa
//! table (assembler.md, "label 和 `.equ` 同名" and "檢查哪些錯誤").

use std::ops::RangeInclusive;

use isa::{
    Accept, Cause, FieldGroup, NumberType, Opcode, OperandKind, Otype, Special, Sysreg, Tag,
};

use crate::{
    error::ErrorKind,
    parser::{Ctx, asm::Operand},
};

/// Checks every operand of `opcode`; the first wrong one gives the error.
pub(super) fn check_operands(
    opcode: Opcode,
    operands: &[Operand],
    ctx: &Ctx,
) -> Result<(), ErrorKind> {
    for (expected, actual) in opcode.operands().iter().zip(operands.iter()) {
        match (expected.kind, actual) {
            (OperandKind::Field(group), Operand::Symbol(ident)) => check_field_name(group, ident)?,
            (OperandKind::Field(group), Operand::Number(num)) => {
                return Err(ErrorKind::NumberNotAllowed { value: *num, group });
            }
            // a number, in an operand that takes only numbers or numbers and labels
            (
                OperandKind::Number {
                    ty,
                    accepts:
                        [Accept::Immediate]
                        | [Accept::Immediate, Accept::Label]
                        | [Accept::Label, Accept::Immediate],
                },
                Operand::Number(num),
            ) => check_range(*num, ty)?,
            // a name, in an operand that takes only numbers
            (
                OperandKind::Number {
                    ty,
                    accepts: [Accept::Immediate],
                },
                Operand::Symbol(ident),
            ) => check_range(lookup_number_only(ctx, ident)?, ty)?,
            // a name, in an operand that takes numbers and labels
            (
                OperandKind::Number {
                    ty,
                    accepts: [Accept::Immediate, Accept::Label] | [Accept::Label, Accept::Immediate],
                },
                Operand::Symbol(ident),
            ) => check_range(lookup_number_or_label(ctx, ident)?, ty)?,

            _ => unreachable!("More combination?"),
        }
    }
    Ok(())
}

/// A name operand: the name must be in the table of its group.
fn check_field_name(group: FieldGroup, ident: &str) -> Result<(), ErrorKind> {
    let known = match group {
        FieldGroup::Tag => Tag::try_from(ident.to_string()).map(drop),
        FieldGroup::Special => Special::try_from(ident.to_string()).map(drop),
        FieldGroup::Otype => Otype::try_from(ident.to_string()).map(drop),
        FieldGroup::Sysreg => Sysreg::try_from(ident.to_string()).map(drop),
        FieldGroup::Cause => Cause::try_from(ident.to_string()).map(drop),
    };
    known.map_err(|name| ErrorKind::UnknownFieldName { name, group })
}

/// The numbers an operand type takes.
fn range(ty: NumberType) -> RangeInclusive<i64> {
    match ty {
        NumberType::U8 => 0..=u8::MAX as i64,
        NumberType::U16 => 0..=u16::MAX as i64,
        NumberType::S16 => i16::MIN as i64..=i16::MAX as i64,
    }
}

fn check_range(value: i64, ty: NumberType) -> Result<(), ErrorKind> {
    if !range(ty).contains(&value) {
        return Err(ErrorKind::OutOfRange { value, ty });
    }
    Ok(())
}

/// A name in an operand that takes only numbers: only the `.equ` table
/// gives a value; a label gives `LabelNotAllowed`.
fn lookup_number_only(ctx: &Ctx, ident: &str) -> Result<i64, ErrorKind> {
    let equ = ctx.consts.get(ident).map(|v| &v[0].1);
    let label = ctx.labels.get(ident).map(|v| v[0].1);

    match (equ, label) {
        (Some(v), _) => Ok(*v),
        (None, Some(_)) => Err(ErrorKind::LabelNotAllowed {
            name: ident.to_string(),
        }),
        (None, None) => Err(ErrorKind::UndefinedEqu {
            name: ident.to_string(),
        }),
    }
}

/// A name in an operand that takes numbers and labels (and a `.word`
/// value): both tables are looked up.
pub(super) fn lookup_number_or_label(ctx: &Ctx, ident: &str) -> Result<i64, ErrorKind> {
    let equ = ctx.consts.get(ident).map(|v| &v[0].1);
    let label = ctx.labels.get(ident).map(|v| v[0].1);

    match (equ, label) {
        (Some(_), Some(_)) => Err(ErrorKind::AmbiguousName {
            name: ident.to_string(),
        }),
        (Some(v), None) => Ok(*v),
        (None, Some(lbl)) => Ok(lbl as i64),
        (None, None) => Err(ErrorKind::UndefinedLabel {
            name: ident.to_string(),
        }),
    }
}
