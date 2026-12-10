// TODO: Complete ISA parsing, hand-written for now

use arbitrary_int::u4;
use bitbybit::{bitenum, bitfield};
use core::fmt;

#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Tag {
    Fixnum = 0b000,
    Cons = 0b001,
    Object = 0b010,
    Closure = 0b011,
    Char = 0b100,
    Code = 0b101,
    Special = 0b110,
    Reserved = 0b111,
}
#[bitenum(u8, exhaustive = false)]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Special {
    Nil = 0x00,
    True = 0x01,
    Unbound = 0x02,
    Eof = 0x03,
}

#[bitenum(u8, exhaustive = false)]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Otype {
    Vector = 0x01,
    String = 0x02,
    Symbol = 0x03,
    Bignum = 0x04,
    Environment = 0x05,
    Bytevector = 0x06,
    Record = 0x07,
}

#[bitenum(u4, exhaustive = false)]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Sysreg {
    Sp = 0b0000,
    Fp = 0b0001,
    Hp = 0b0010,
    Hl = 0b0011,
    Env = 0b0100,
    Tvec = 0b0101,
    Epc = 0b0110,
    Cause = 0b0111,
    Gb = 0b1000,
    Status = 0b1001,
}

// The names are the keys of [fields.sysreg] in docs/slm32-v0.2.4.toml.
impl fmt::Display for Sysreg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Sp => "sp",
            Self::Fp => "fp",
            Self::Hp => "hp",
            Self::Hl => "hl",
            Self::Env => "env",
            Self::Tvec => "tvec",
            Self::Epc => "epc",
            Self::Cause => "cause",
            Self::Gb => "gb",
            Self::Status => "status",
        };
        f.write_str(name)
    }
}

#[bitenum(u8, exhaustive = false)]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    TypeError = 0x01,
    Overflow = 0x02,
    DivZero = 0x03,
    Bounds = 0x04,
    HeapFull = 0x05,
    Invalid = 0x06,
    Alignment = 0x07,
    BadFrame = 0x08,
    Unimpl = 0x09,
    Vblank = 0x10,
    User = 0x80,
}

#[bitenum(u8, exhaustive = false)]
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Opcode {
    // System
    Nop = 0x00,
    Halt = 0x01,
    Trap = 0x02,
    Iret = 0x03,
    Rdreg = 0x04,
    Wrreg = 0x05,
    In = 0x06,
    Out = 0x07,

    // Stack / literals
    Pushi = 0x10,
    Pushraw = 0x11,
    Pushspecial = 0x12,
    Pushcode = 0x13,
    Dup = 0x14,
    Drop = 0x15,
    Swap = 0x16,
    Over = 0x17,
    Rot = 0x18,
    Pick = 0x19,
    Pushptr = 0x1A,

    // Raw ALU -- 001xxxxx
    Radd = 0x20,
    Rsub = 0x21,
    Rand = 0x22,
    Ror = 0x23,
    Rxor = 0x24,
    Rnot = 0x25,
    Rshl = 0x26,
    Rshr = 0x27,
    Rsar = 0x28,
    Req = 0x29,
    Rult = 0x2A,
    Rslt = 0x2B,

    // Control flow
    Jmp = 0x40,
    JmpStar = 0x41,
    Brnil = 0x42,
    Brtrue = 0x43,
    Call = 0x44,
    Callc = 0x45,
    Ret = 0x46,
    Tailcall = 0x47,
    Tailcallc = 0x48,

    // Raw memory
    Load8 = 0x50,
    Load16 = 0x51,
    Load32 = 0x52,
    Store8 = 0x53,
    Store16 = 0x54,
    Store32 = 0x55,
    LoadAbs = 0x56,
    StoreAbs = 0x57,

    // CONS / heap objects
    Cons = 0x60,
    Car = 0x61,
    Cdr = 0x62,
    Rplaca = 0x63,
    Rplacd = 0x64,
    Alloc = 0x65,
    Allocv = 0x66,
    Objref = 0x67,
    Objset = 0x68,
    Objlen = 0x69,
    Objtype = 0x6A,

    // Frames / environments / closures
    Enter = 0x70,
    Ldarg = 0x71,
    Starg = 0x72,
    Ldlocal = 0x73,
    Stlocal = 0x74,
    Ldenv = 0x75,
    Stenv = 0x76,
    Makeenv = 0x77,
    Makeclosure = 0x78,
    Closureenv = 0x79,
    Closurecode = 0x7A,
    Ldglobal = 0x7B,
    Stglobal = 0x7C,
    Argc = 0x7D,
    Argref = 0x7E,

    // FIXNUM ALU -- 100xxxxx
    Fxadd = 0x80,
    Fxsub = 0x81,
    Fxeq = 0x89,
    Fxlt = 0x8B,
    Fxmul = 0x8C,
    Fxdiv = 0x8D,
    Fxmod = 0x8E,
    Fxneg = 0x8F,
    Fxle = 0x90,
    Fxgt = 0x91,
    Fxge = 0x92,

    // Tagged / conversion ALU -- 101xxxxx
    Rawfix = 0xA6,
    Codeaddr = 0xA7,
    Fixraw = 0xA8,
    Eq = 0xA9,
    Tagof = 0xB3,
    Ptraddr = 0xB4,
    Settag = 0xB5,
    Tagp = 0xB6,
}

impl Opcode {
    pub const fn is_opt(self) -> bool {
        matches!(
            self,
            Self::In
                | Self::Out
                | Self::Fxmul
                | Self::Fxdiv
                | Self::Fxmod
                | Self::Tailcall
                | Self::Tailcallc
                | Self::Load8
                | Self::Load16
                | Self::Store8
                | Self::Store16
        )
    }
}

#[bitfield(u32, debug)]
pub struct Word {
    #[bits(24..=31, rw)]
    pub opcode: u8,
    #[bits(16..=23, rw)]
    pub byte2: u8,
    #[bits(20..=23, rw)]
    pub sysreg: u4,
    #[bits(21..=23, rw)]
    pub tag: Tag,
    #[bits(0..=15, rw)]
    pub imm16: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Instruction {
    // System
    Nop,
    Halt,
    /// `trap cause`
    Trap(Cause),
    Iret,
    /// `rdreg sysreg`
    Rdreg(Sysreg),
    /// `wrreg sysreg`
    Wrreg(Sysreg),
    In,
    Out,

    // Stack / literals
    /// `pushi imm`，S16
    Pushi(i16),
    /// `pushraw imm`，U16
    Pushraw(u16),
    /// `pushspecial special`
    Pushspecial(Special),
    /// `pushcode addr`，U16
    Pushcode(u16),
    Dup,
    Drop,
    Swap,
    Over,
    Rot,
    /// `pick n`，U8
    Pick(u8),
    /// `pushptr tag, addr`。規格要求 tag 為 cons / object / closure，型別不限制。
    Pushptr {
        tag: Tag,
        addr: u16,
    },

    // Raw ALU
    Radd,
    Rsub,
    Rand,
    Ror,
    Rxor,
    Rnot,
    Rshl,
    Rshr,
    Rsar,
    Req,
    Rult,
    Rslt,

    // FIXNUM ALU
    Fxadd,
    Fxsub,
    Fxeq,
    Fxlt,
    Fxmul,
    Fxdiv,
    Fxmod,
    Fxneg,
    Fxle,
    Fxgt,
    Fxge,

    // Tagged / conversion ALU
    Rawfix,
    Codeaddr,
    Fixraw,
    Eq,
    Tagof,
    Ptraddr,
    /// `settag tag`
    Settag(Tag),
    /// `tagp tag`
    Tagp(Tag),

    // Control flow
    /// `jmp addr`
    Jmp(u16),
    JmpStar,
    /// `brnil addr`
    Brnil(u16),
    /// `brtrue addr`
    Brtrue(u16),
    /// `call target, argc`
    Call {
        target: u16,
        argc: u8,
    },
    /// `callc argc`
    Callc {
        argc: u8,
    },
    Ret,
    /// `tailcall target, argc`
    Tailcall {
        target: u16,
        argc: u8,
    },
    /// `tailcallc argc`
    Tailcallc {
        argc: u8,
    },

    // Raw memory
    Load8,
    Load16,
    Load32,
    Store8,
    Store16,
    Store32,
    /// `load_abs addr`
    LoadAbs(u16),
    /// `store_abs addr`
    StoreAbs(u16),

    // CONS / heap objects
    Cons,
    Car,
    Cdr,
    Rplaca,
    Rplacd,
    /// `alloc otype, len`
    Alloc {
        otype: Otype,
        len: u16,
    },
    /// `allocv otype`
    Allocv(Otype),
    Objref,
    Objset,
    Objlen,
    Objtype,

    // Frames / environments / closures
    /// `enter n`
    Enter(u8),
    /// `ldarg n`
    Ldarg(u8),
    /// `starg n`
    Starg(u8),
    /// `ldlocal n`
    Ldlocal(u8),
    /// `stlocal n`
    Stlocal(u8),
    /// `ldenv n`
    Ldenv(u8),
    /// `stenv n`
    Stenv(u8),
    /// `makeenv n`
    Makeenv(u8),
    /// `makeclosure addr`
    Makeclosure(u16),
    Closureenv,
    Closurecode,
    /// `ldglobal n`，U16
    Ldglobal(u16),
    /// `stglobal n`，U16
    Stglobal(u16),
    Argc,
    Argref,
}

macro_rules! opcode_map {
    (
        nullary: [$($n:ident),* $(,)?]
        operand: [$($o:ident $p:tt),* $(,)?]
    ) => {
        impl Instruction {
            pub const fn opcode(&self) -> Opcode {
                match self {
                    $(Self::$n => Opcode::$n,)*
                    $(Self::$o $p => Opcode::$o,)*
                }
            }

            const fn from_nullary(op: Opcode) -> Option<Self> {
                match op {
                    $(Opcode::$n => Some(Self::$n),)*
                    _ => None,
                }
            }
        }
    };
}

opcode_map! {
    nullary: [
        Nop, Halt, Iret, In, Out,
        Dup, Drop, Swap, Over, Rot,
        Radd, Rsub, Rand, Ror, Rxor, Rnot, Rshl, Rshr, Rsar, Req, Rult, Rslt,
        Fxadd, Fxsub, Fxeq, Fxlt, Fxmul, Fxdiv, Fxmod, Fxneg, Fxle, Fxgt, Fxge,
        Rawfix, Codeaddr, Fixraw, Eq, Tagof, Ptraddr,
        JmpStar, Ret,
        Load8, Load16, Load32, Store8, Store16, Store32,
        Cons, Car, Cdr, Rplaca, Rplacd, Objref, Objset, Objlen, Objtype,
        Closureenv, Closurecode, Argc, Argref,
    ]
    operand: [
        Trap(..), Rdreg(..), Wrreg(..),
        Pushi(..), Pushraw(..), Pushspecial(..), Pushcode(..), Pick(..), Pushptr { .. },
        Settag(..), Tagp(..),
        Jmp(..), Brnil(..), Brtrue(..),
        Call { .. }, Callc { .. }, Tailcall { .. }, Tailcallc { .. },
        LoadAbs(..), StoreAbs(..),
        Alloc { .. }, Allocv(..),
        Enter(..), Ldarg(..), Starg(..), Ldlocal(..), Stlocal(..),
        Ldenv(..), Stenv(..), Makeenv(..), Makeclosure(..),
        Ldglobal(..), Stglobal(..),
    ]
}

impl Instruction {
    pub const fn is_opt(&self) -> bool {
        self.opcode().is_opt()
    }

    pub const fn encode(self) -> u32 {
        self.to_word().raw_value()
    }

    pub const fn to_word(self) -> Word {
        use Instruction as I;

        let w = Word::new_with_raw_value(0).with_opcode(self.opcode().raw_value());
        match self {
            I::Trap(c) => w.with_byte2(c.raw_value()),
            I::Rdreg(r) | I::Wrreg(r) => w.with_sysreg(r.raw_value()),
            I::Pushspecial(s) => w.with_byte2(s.raw_value()),
            I::Allocv(o) => w.with_byte2(o.raw_value()),
            I::Alloc { otype, len } => w.with_byte2(otype.raw_value()).with_imm16(len),

            I::Settag(t) | I::Tagp(t) => w.with_tag(t),
            I::Pushptr { tag, addr } => w.with_tag(tag).with_imm16(addr),

            I::Pushi(v) => w.with_imm16(v as u16),
            I::Pushraw(v)
            | I::Pushcode(v)
            | I::Jmp(v)
            | I::Brnil(v)
            | I::Brtrue(v)
            | I::LoadAbs(v)
            | I::StoreAbs(v)
            | I::Makeclosure(v)
            | I::Ldglobal(v)
            | I::Stglobal(v) => w.with_imm16(v),

            I::Pick(n)
            | I::Callc { argc: n }
            | I::Tailcallc { argc: n }
            | I::Enter(n)
            | I::Ldarg(n)
            | I::Starg(n)
            | I::Ldlocal(n)
            | I::Stlocal(n)
            | I::Ldenv(n)
            | I::Stenv(n)
            | I::Makeenv(n) => w.with_byte2(n),

            I::Call { target, argc } | I::Tailcall { target, argc } => {
                w.with_byte2(argc).with_imm16(target)
            }

            // 沒有 operand 的指令
            _ => w,
        }
    }

    pub fn decode(raw: u32) -> Result<Self, DecodeError> {
        use Instruction as I;
        use Opcode as O;

        let w = Word::new_with_raw_value(raw);
        let op =
            O::new_with_raw_value(w.opcode()).map_err(|opcode| DecodeError::Unimpl { opcode })?;

        if let Some(i) = Self::from_nullary(op) {
            return Ok(i);
        }

        let (b, imm) = (w.byte2(), w.imm16());
        let sysreg = || {
            Sysreg::new_with_raw_value(w.sysreg())
                .map_err(|sysreg| DecodeError::ReservedSysreg { sysreg })
        };
        let cause = || Cause::new_with_raw_value(b).map_err(unknown(FieldKind::Cause));
        let special = || Special::new_with_raw_value(b).map_err(unknown(FieldKind::Special));
        let otype = || Otype::new_with_raw_value(b).map_err(unknown(FieldKind::Otype));

        Ok(match op {
            O::Trap => I::Trap(cause()?),
            O::Rdreg => I::Rdreg(sysreg()?),
            O::Wrreg => I::Wrreg(sysreg()?),

            O::Pushi => I::Pushi(imm as i16),
            O::Pushraw => I::Pushraw(imm),
            O::Pushspecial => I::Pushspecial(special()?),
            O::Pushcode => I::Pushcode(imm),
            O::Pick => I::Pick(b),
            O::Pushptr => I::Pushptr {
                tag: w.tag(),
                addr: imm,
            },

            O::Settag => I::Settag(w.tag()),
            O::Tagp => I::Tagp(w.tag()),

            O::Jmp => I::Jmp(imm),
            O::Brnil => I::Brnil(imm),
            O::Brtrue => I::Brtrue(imm),
            O::Call => I::Call {
                target: imm,
                argc: b,
            },
            O::Callc => I::Callc { argc: b },
            O::Tailcall => I::Tailcall {
                target: imm,
                argc: b,
            },
            O::Tailcallc => I::Tailcallc { argc: b },

            O::LoadAbs => I::LoadAbs(imm),
            O::StoreAbs => I::StoreAbs(imm),

            O::Alloc => I::Alloc {
                otype: otype()?,
                len: imm,
            },
            O::Allocv => I::Allocv(otype()?),

            O::Enter => I::Enter(b),
            O::Ldarg => I::Ldarg(b),
            O::Starg => I::Starg(b),
            O::Ldlocal => I::Ldlocal(b),
            O::Stlocal => I::Stlocal(b),
            O::Ldenv => I::Ldenv(b),
            O::Stenv => I::Stenv(b),
            O::Makeenv => I::Makeenv(b),
            O::Makeclosure => I::Makeclosure(imm),
            O::Ldglobal => I::Ldglobal(imm),
            O::Stglobal => I::Stglobal(imm),

            _ => unreachable!("沒有 operand 的 opcode 已由 from_nullary 處理"),
        })
    }
}

impl TryFrom<u32> for Instruction {
    type Error = DecodeError;
    fn try_from(raw: u32) -> Result<Self, DecodeError> {
        Self::decode(raw)
    }
}

impl From<Instruction> for u32 {
    fn from(i: Instruction) -> u32 {
        i.encode()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Cause,
    Special,
    Otype,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// 本規格未定義或 reserved 的 opcode。
    Unimpl { opcode: u8 },
    /// rdreg / wrreg 用到 reserved 的 sysreg（1010..1111）。
    ReservedSysreg { sysreg: u4 },
    /// trap / pushspecial / alloc / allocv 的名字欄位是沒有定義的值。
    UnknownField { field: FieldKind, value: u8 },
}

impl DecodeError {
    /// 規格要求硬體觸發的 trap。`None` 表示規格沒有定義。
    pub const fn cause(self) -> Option<Cause> {
        match self {
            Self::Unimpl { .. } => Some(Cause::Unimpl),
            Self::ReservedSysreg { .. } => Some(Cause::Invalid),
            Self::UnknownField { .. } => None,
        }
    }
}

fn unknown(field: FieldKind) -> impl Fn(u8) -> DecodeError {
    move |value| DecodeError::UnknownField { field, value }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Unimpl { opcode } => write!(f, "opcode {opcode:#04x} 未定義或 reserved"),
            Self::ReservedSysreg { sysreg } => write!(f, "sysreg 編號 {sysreg} 是 reserved"),
            Self::UnknownField { field, value } => {
                write!(f, "{field:?} 欄位的值 {value:#04x} 沒有定義")
            }
        }
    }
}

impl core::error::Error for DecodeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use Instruction as I;

    #[test]
    fn encodings_match_spec() {
        let cases: &[(Instruction, u32)] = &[
            (I::Nop, 0x0000_0000),
            (
                I::Call {
                    target: 0x1234,
                    argc: 3,
                },
                0x4403_1234,
            ),
            (I::Rdreg(Sysreg::Epc), 0x0460_0000), // aaaa0000 = 0110_0000
            (I::Settag(Tag::Closure), 0xB560_0000), // aaa00000 = 011_00000
            (
                I::Pushptr {
                    tag: Tag::Cons,
                    addr: 0x0100,
                },
                0x1A20_0100,
            ),
            (I::Pushi(-1), 0x1000_FFFF),
            (I::Pushspecial(Special::Nil), 0x1200_0000), // pushnil
            (
                I::Alloc {
                    otype: Otype::Vector,
                    len: 4,
                },
                0x6501_0004,
            ),
            (I::Trap(Cause::User), 0x0280_0000),
        ];
        for &(i, raw) in cases {
            assert_eq!(i.encode(), raw, "{i:?}");
            assert_eq!(Instruction::decode(raw), Ok(i), "{raw:#010x}");
        }
    }

    #[test]
    fn every_defined_opcode_round_trips() {
        let mut ok = 0;
        for op in 0..=255u32 {
            if let Ok(i) = Instruction::decode(op << 24) {
                assert_eq!(i.opcode().raw_value() as u32, op);
                assert_eq!(i.encode(), op << 24);
                ok += 1;
            }
        }
        // 93 個 opcode，扣掉欄位全 0 時無效的 trap / alloc / allocv。
        assert_eq!(ok, 90);
    }

    #[test]
    fn errors() {
        assert_eq!(
            Instruction::decode(0x0900_0000),
            Err(DecodeError::Unimpl { opcode: 0x09 })
        );
        assert_eq!(
            Instruction::decode(0x04A0_0000),
            Err(DecodeError::ReservedSysreg {
                sysreg: u4::new(0b1010)
            })
        );
        assert_eq!(Instruction::decode(0x0200_0000).unwrap_err().cause(), None);
    }

    #[test]
    fn zero_bits_are_not_checked() {
        assert_eq!(Instruction::decode(0x0000_00FF), Ok(I::Nop));
    }
}
