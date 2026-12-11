//! The `operands` of each [[instructions]] entry, copied by hand from
//! docs/slm32-v0.2.4.toml. The order is the order they are written in
//! (comma-separated in assembly), not their place in `pattern`.
//! The aliases (`pushnil` and the others) have no operands.
//! tests/spec_operands.rs checks this table against the spec file.

use crate::Opcode;

/// One entry of an instruction's `operands` list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Operand {
    /// `letter`: which letters of `pattern` hold this operand.
    pub letter: char,
    /// `type`.
    pub kind: OperandKind,
}

/// The `type` of an operand: a name from a [fields.<group>] table, or a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OperandKind {
    /// `type = "fields.<group>"`. Has no `accepts`.
    Field(FieldGroup),
    /// `type = "U8"`, `"U16"` or `"S16"`, with its `accepts` list.
    Number {
        ty: NumberType,
        accepts: &'static [Accept],
    },
}

/// The five [fields.<group>] tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldGroup {
    Tag,
    Special,
    Otype,
    Sysreg,
    Cause,
}

/// The number types. U takes only non-negative numbers, S takes signed numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumberType {
    U8,
    U16,
    S16,
}

/// The values of `accepts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Accept {
    Immediate,
    Label,
}

impl FieldGroup {
    /// The group name as the spec writes it after `fields.`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tag => "tag",
            Self::Special => "special",
            Self::Otype => "otype",
            Self::Sysreg => "sysreg",
            Self::Cause => "cause",
        }
    }
}

impl NumberType {
    /// The type as the spec writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::U8 => "U8",
            Self::U16 => "U16",
            Self::S16 => "S16",
        }
    }
}

impl Accept {
    /// The value as the spec writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Immediate => "immediate",
            Self::Label => "label",
        }
    }
}

const IMM: &[Accept] = &[Accept::Immediate];
const IMM_LABEL: &[Accept] = &[Accept::Immediate, Accept::Label];

const fn field(letter: char, group: FieldGroup) -> Operand {
    Operand {
        letter,
        kind: OperandKind::Field(group),
    }
}

const fn number(letter: char, ty: NumberType, accepts: &'static [Accept]) -> Operand {
    Operand {
        letter,
        kind: OperandKind::Number { ty, accepts },
    }
}

use FieldGroup as F;
use NumberType::{S16, U8, U16};

// The operand lists that occur in the spec. Named constants, because a
// `const fn` call inside `&[...]` is not promoted to `'static`.
const CAUSE: &[Operand] = &[field('a', F::Cause)];
const SYSREG: &[Operand] = &[field('a', F::Sysreg)];
const SPECIAL: &[Operand] = &[field('a', F::Special)];
const TAG: &[Operand] = &[field('a', F::Tag)];
const OTYPE: &[Operand] = &[field('a', F::Otype)];
const S16_IMM: &[Operand] = &[number('a', S16, IMM)];
const U8_IMM: &[Operand] = &[number('a', U8, IMM)];
const U16_IMM: &[Operand] = &[number('a', U16, IMM)];
const U16_IMM_LABEL: &[Operand] = &[number('a', U16, IMM_LABEL)];
const TAG_U16_IMM_LABEL: &[Operand] = &[field('a', F::Tag), number('b', U16, IMM_LABEL)];
const U16_IMM_LABEL_U8_IMM: &[Operand] = &[number('a', U16, IMM_LABEL), number('b', U8, IMM)];
const OTYPE_U16_IMM: &[Operand] = &[field('a', F::Otype), number('b', U16, IMM)];

impl Opcode {
    /// The `operands` of this instruction in the spec, in writing order.
    /// Empty when the entry has no `operands` key.
    pub const fn operands(self) -> &'static [Operand] {
        match self {
            Self::Trap => CAUSE,
            Self::Rdreg | Self::Wrreg => SYSREG,

            Self::Pushi => S16_IMM,
            Self::Pushraw | Self::Pushcode => U16_IMM_LABEL,
            Self::Pushspecial => SPECIAL,
            Self::Pick => U8_IMM,
            Self::Pushptr => TAG_U16_IMM_LABEL,

            Self::Settag | Self::Tagp => TAG,

            Self::Jmp | Self::Brnil | Self::Brtrue => U16_IMM_LABEL,
            Self::Call | Self::Tailcall => U16_IMM_LABEL_U8_IMM,
            Self::Callc | Self::Tailcallc => U8_IMM,

            Self::LoadAbs | Self::StoreAbs => U16_IMM_LABEL,

            Self::Alloc => OTYPE_U16_IMM,
            Self::Allocv => OTYPE,

            Self::Enter
            | Self::Ldarg
            | Self::Starg
            | Self::Ldlocal
            | Self::Stlocal
            | Self::Ldenv
            | Self::Stenv
            | Self::Makeenv => U8_IMM,
            Self::Makeclosure => U16_IMM_LABEL,
            Self::Ldglobal | Self::Stglobal => U16_IMM,

            Self::Nop
            | Self::Halt
            | Self::Iret
            | Self::In
            | Self::Out
            | Self::Dup
            | Self::Drop
            | Self::Swap
            | Self::Over
            | Self::Rot
            | Self::Radd
            | Self::Rsub
            | Self::Rand
            | Self::Ror
            | Self::Rxor
            | Self::Rnot
            | Self::Rshl
            | Self::Rshr
            | Self::Rsar
            | Self::Req
            | Self::Rult
            | Self::Rslt
            | Self::Fxadd
            | Self::Fxsub
            | Self::Fxeq
            | Self::Fxlt
            | Self::Fxmul
            | Self::Fxdiv
            | Self::Fxmod
            | Self::Fxneg
            | Self::Fxle
            | Self::Fxgt
            | Self::Fxge
            | Self::Rawfix
            | Self::Codeaddr
            | Self::Fixraw
            | Self::Eq
            | Self::Tagof
            | Self::Ptraddr
            | Self::JmpStar
            | Self::Ret
            | Self::Load8
            | Self::Load16
            | Self::Load32
            | Self::Store8
            | Self::Store16
            | Self::Store32
            | Self::Cons
            | Self::Car
            | Self::Cdr
            | Self::Rplaca
            | Self::Rplacd
            | Self::Objref
            | Self::Objset
            | Self::Objlen
            | Self::Objtype
            | Self::Closureenv
            | Self::Closurecode
            | Self::Argc
            | Self::Argref => &[],
        }
    }
}
