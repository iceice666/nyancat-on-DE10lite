use crate::memory::N;

#[derive(Debug, thiserror::Error)]
pub enum EmuError {
    #[error("Read uninitialized system register")]
    ReadUninitializedSysReg,
    #[error("Read uninitialized memory at {addr}")]
    ReadUninitializedMemory { addr: u32 },
    #[error("Expected range in [0, {N}), found {addr}")]
    AddrOutOfBound { addr: u32 },
    #[error("Invalid instruction {0}")]
    InstructionDecode(#[from] isa::DecodeError),
    #[error("Misaligned register value")]
    MisalignedRegisterValue,
}

