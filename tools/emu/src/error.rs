use crate::memory::N;
use isa::Instruction;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Read uninitialized system register")]
    ReadUninitializedSysReg { pc: u32, inst: Instruction },
    #[error("Expected range in [0, {N}), found {addr}")]
    AddrOutOfBound { addr: u32 },
    #[error("Invalid instruction {0}")]
    InstructionDecode(#[from] isa::DecodeError),
}
