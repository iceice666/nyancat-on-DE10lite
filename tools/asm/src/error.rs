use isa::{FieldGroup, NumberType};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{file}:{line}: {kind}")]
pub struct AsmError {
    pub file: String,
    pub line: usize,
    pub kind: ErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorKind {
    #[error("unexpected char {0:?}")]
    UnexpectedChar(char),

    #[error("invalid number {0}")]
    BadNumber(String),

    #[error("unknown directive .{0}")]
    UnknownDirective(String),

    #[error("invalid directive args, usage: {0}")]
    BadDirectiveArgs(&'static str),

    #[error("expected statement")]
    ExpectedStatement,

    #[error("expected operand")]
    ExpectedOperand,

    #[error("expected comma between operands")]
    ExpectedComma,

    #[error("duplicated symbol {name} found at multiple places: {places}")]
    SymbolCollision { name: String, places: String },

    #[error("misaligned address: {addr}")]
    MisalignedAddress { addr: usize },

    #[error("org point to backward area: {addr:#010x}, current {pc:#010x}")]
    OrgGoingBackward { addr: u32, pc: u32 },

    #[error("unknown opcode: {opcode}")]
    UnknownOpcode { opcode: String },

    #[error("invalid operands count, expected: {expected}, actual: {actual}")]
    InvalidOperandsCount { actual: usize, expected: usize },

    // The rest of the error list in docs/assembler.md ("檢查哪些錯誤").
    /// A named operand (`rdreg`, `settag`, ...) whose name is not in that
    /// [fields.<group>] table of the spec.
    #[error("`{name}` is not a {} name", .group.name())]
    UnknownFieldName { name: String, group: FieldGroup },

    /// A number outside the range of its operand type (U8, U16, S16).
    #[error("{value} is out of range for {}", .ty.name())]
    OutOfRange { value: i64, ty: NumberType },

    /// A `.word` value outside 32 bits: -0x80000000 to 0xFFFFFFFF
    /// ("`.word` 的值的範圍").
    #[error("{value} does not fit in a .word (-0x80000000 to 0xffffffff)")]
    WordOutOfRange { value: i64 },

    /// A label that is not defined in any file.
    #[error("label `{name}` is not defined")]
    UndefinedLabel { name: String },

    /// A name in an operand that takes only numbers, with no `.equ` of that
    /// name and no label of that name ("`.equ` 的名字沒定義").
    #[error("`{name}` is not defined by .equ")]
    UndefinedEqu { name: String },

    /// A name that is both a label and an `.equ`, in an operand that takes
    /// a number or a label ("label 和 .equ 同名").
    #[error("`{name}` is both a label and an .equ")]
    AmbiguousName { name: String },

    /// A label in an operand that takes only numbers.
    #[error("`{name}` is a label, but this operand takes only numbers")]
    LabelNotAllowed { name: String },

    /// A number in an operand that takes a name of a [fields.<group>] table,
    /// such as `trap 129` or `rdreg 3`.
    #[error("this operand takes a {} name, not the number {value}", .group.name())]
    NumberNotAllowed { value: i64, group: FieldGroup },

    /// After all files are placed, a `jmp`, `call` or other 16-bit target
    /// is a label above 0xFFFF ("多個檔案怎麼合成一份").
    #[error("label `{name}` is at {addr:#010x}, beyond the 16-bit target range")]
    TargetOver64K { name: String, addr: u32 },
}
