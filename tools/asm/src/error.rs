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

    #[error("invalid operands count: {count}")]
    InvalidOperandsCount { count: usize },
}
