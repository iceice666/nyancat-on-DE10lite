use core::fmt;

use isa::{Sysreg, Tag};

/// Errors from the checks that are stricter than the hardware.
/// The messages follow the reason table in docs/emulator.md
/// ("終端機的輸出和狀態碼"): a fixed short phrase, a space, then the value.
#[derive(Debug, thiserror::Error)]
pub enum EmuError {
    #[error("uninitialized read {addr:#010x}")]
    ReadUninitializedMemory { addr: u32 },
    #[error("read frame buffer {addr:#010x}")]
    ReadFrameBuffer { addr: u32 },
    #[error("write sdram {addr:#010x}")]
    WriteSdram { addr: u32 },
    #[error("read write-only io {addr:#010x}")]
    ReadWriteOnlyIo { addr: u32 },
    #[error("write read-only io {addr:#010x}")]
    WriteReadOnlyIo { addr: u32 },
    #[error("unmapped address {addr:#010x}")]
    AddrOutOfBound { addr: u32 },
    #[error("no sdram data {addr:#010x}")]
    NoSdramData { addr: u32 },
    /// `ldenv` / `stenv`: `ENV` is not an environment object. `env` is the value of `ENV`.
    #[error("env not environment {env:#010x}")]
    EnvNotEnvironment { env: u32 },
    /// `ldenv` / `stenv`: the slot `%a` is past the length of the environment.
    #[error("env slot out of range {slot:#010x}")]
    EnvSlotOutOfRange { slot: u8 },
    /// `makeclosure`: the value is neither NIL nor an environment object.
    #[error("closure env not environment {value:#010x}")]
    ClosureEnvNotEnvironment { value: u32 },
    #[error("unset register {reg}")]
    ReadUninitializedSysReg { reg: Sysreg },
    #[error("misaligned {what} {value:#010x}")]
    MisalignedRegisterValue { what: Misaligned, value: u32 },
    /// `pushptr`: the tag is not cons, object or closure. The value is the tag field.
    #[error("bad pushptr tag {:#010x}", u32::from(.tag.raw_value()))]
    BadPushptrTag { tag: Tag },
    /// An instruction that uses the current frame (`ldarg`, `ldlocal`, `argc`, ...)
    /// runs while `FP` is 0. The value is `FP`.
    #[error("no frame {fp:#010x}")]
    NoFrame { fp: u32 },
    /// `trap`: the cause field is not in the spec's cause table (including 0).
    /// The value is the cause field.
    #[error("unknown cause {value:#010x}")]
    UnknownCause { value: u8 },
    /// `pushspecial`: the special field is not in the spec's special table.
    /// The value is the special field.
    #[error("unknown special {value:#010x}")]
    UnknownSpecial { value: u8 },
    /// `alloc` / `allocv`: the otype field is not in the spec's otype table.
    /// The value is the otype field.
    #[error("unknown otype {value:#010x}")]
    UnknownOtype { value: u8 },
    #[error("Invalid instruction {0}")]
    InstructionDecode(#[from] isa::DecodeError),
}

/// What was misaligned: `pc`, `sp`, `fp`, `gb` must be multiples of 4,
/// `hp` and the address of `pushptr` multiples of 8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Misaligned {
    Pc,
    Sp,
    Fp,
    Gb,
    Hp,
    Pushptr,
}

impl fmt::Display for Misaligned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Pc => "pc",
            Self::Sp => "sp",
            Self::Fp => "fp",
            Self::Gb => "gb",
            Self::Hp => "hp",
            Self::Pushptr => "pushptr",
        };
        f.write_str(name)
    }
}
