//! The names of the SLM32 spec, copied by hand from docs/slm32-v0.2.4.toml:
//! the keys of the five [fields.<group>] tables, the instruction names of the
//! [[instructions]] entries, and the four entries with `alias_of`.
//!
//! Names are matched exactly, as the spec writes them (all lowercase).
//! Whether a tool also accepts other spellings, such as upper case, is up to
//! the tool. tests/spec_names.rs checks every table against the spec file.

use crate::{Cause, Instruction, Opcode, Otype, Special, Sysreg, Tag};

/// Makes, from one list, the table `NAMES`, `name()` and `from_name()`.
/// `name()` is a `match` on every variant, so leaving a variant out does not compile.
macro_rules! names {
    ($ty:ident, $source:literal, [$($name:literal => $variant:ident),* $(,)?]) => {
        impl $ty {
            #[doc = concat!("Every name of ", $source, " in docs/slm32-v0.2.4.toml, in the order of that file.")]
            pub const NAMES: &'static [(&'static str, $ty)] = &[$(($name, $ty::$variant)),*];

            #[doc = concat!("The name ", $source, " gives this value.")]
            pub const fn name(self) -> &'static str {
                match self {
                    $($ty::$variant => $name,)*
                }
            }

            #[doc = concat!("The value of a name of ", $source, ". Exact match; `None` when the name is not in the table.")]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $($name => Some($ty::$variant),)*
                    _ => None,
                }
            }
        }
    };
}

names!(Tag, "[fields.tag]", [
    "fixnum" => Fixnum,
    "cons" => Cons,
    "object" => Object,
    "closure" => Closure,
    "char" => Char,
    "code" => Code,
    "special" => Special,
    "reserved" => Reserved,
]);

names!(Special, "[fields.special]", [
    "nil" => Nil,
    "true" => True,
    "unbound" => Unbound,
    "eof" => Eof,
]);

names!(Otype, "[fields.otype]", [
    "vector" => Vector,
    "string" => String,
    "symbol" => Symbol,
    "bignum" => Bignum,
    "environment" => Environment,
    "bytevector" => Bytevector,
    "record" => Record,
]);

names!(Sysreg, "[fields.sysreg]", [
    "sp" => Sp,
    "fp" => Fp,
    "hp" => Hp,
    "hl" => Hl,
    "env" => Env,
    "tvec" => Tvec,
    "epc" => Epc,
    "cause" => Cause,
    "gb" => Gb,
    "status" => Status,
]);

names!(Cause, "[fields.cause]", [
    "type_error" => TypeError,
    "overflow" => Overflow,
    "div_zero" => DivZero,
    "bounds" => Bounds,
    "heap_full" => HeapFull,
    "invalid" => Invalid,
    "alignment" => Alignment,
    "bad_frame" => BadFrame,
    "unimpl" => Unimpl,
    "vblank" => Vblank,
    "user" => User,
]);

/// `TryFrom<String>` for a type with `from_name()`: the same exact match.
/// The error gives the name back, so the caller can put it in a message.
macro_rules! try_from_string {
    ($($ty:ident),* $(,)?) => {
        $(
            impl TryFrom<String> for $ty {
                type Error = String;

                fn try_from(name: String) -> Result<Self, Self::Error> {
                    $ty::from_name(&name).ok_or(name)
                }
            }
        )*
    };
}

try_from_string!(Tag, Special, Otype, Sysreg, Cause);

// The [[instructions]] entries without `alias_of`: one per opcode.
names!(Opcode, "the [[instructions]] entries (without the aliases)", [
    "nop" => Nop,
    "halt" => Halt,
    "trap" => Trap,
    "iret" => Iret,
    "rdreg" => Rdreg,
    "wrreg" => Wrreg,
    "in" => In,
    "out" => Out,
    "pushi" => Pushi,
    "pushraw" => Pushraw,
    "pushspecial" => Pushspecial,
    "pushcode" => Pushcode,
    "dup" => Dup,
    "drop" => Drop,
    "swap" => Swap,
    "over" => Over,
    "rot" => Rot,
    "pick" => Pick,
    "pushptr" => Pushptr,
    "radd" => Radd,
    "rsub" => Rsub,
    "rand" => Rand,
    "ror" => Ror,
    "rxor" => Rxor,
    "rnot" => Rnot,
    "rshl" => Rshl,
    "rshr" => Rshr,
    "rsar" => Rsar,
    "req" => Req,
    "rult" => Rult,
    "rslt" => Rslt,
    "fxadd" => Fxadd,
    "fxsub" => Fxsub,
    "fxeq" => Fxeq,
    "fxlt" => Fxlt,
    "fxmul" => Fxmul,
    "fxdiv" => Fxdiv,
    "fxmod" => Fxmod,
    "fxneg" => Fxneg,
    "fxle" => Fxle,
    "fxgt" => Fxgt,
    "fxge" => Fxge,
    "rawfix" => Rawfix,
    "codeaddr" => Codeaddr,
    "fixraw" => Fixraw,
    "eq" => Eq,
    "tagof" => Tagof,
    "ptraddr" => Ptraddr,
    "settag" => Settag,
    "tagp" => Tagp,
    "jmp" => Jmp,
    "jmp_star" => JmpStar,
    "brnil" => Brnil,
    "brtrue" => Brtrue,
    "call" => Call,
    "callc" => Callc,
    "ret" => Ret,
    "tailcall" => Tailcall,
    "tailcallc" => Tailcallc,
    "load_8" => Load8,
    "load_16" => Load16,
    "load_32" => Load32,
    "store_8" => Store8,
    "store_16" => Store16,
    "store_32" => Store32,
    "load_abs" => LoadAbs,
    "store_abs" => StoreAbs,
    "cons" => Cons,
    "car" => Car,
    "cdr" => Cdr,
    "rplaca" => Rplaca,
    "rplacd" => Rplacd,
    "alloc" => Alloc,
    "allocv" => Allocv,
    "objref" => Objref,
    "objset" => Objset,
    "objlen" => Objlen,
    "objtype" => Objtype,
    "enter" => Enter,
    "ldarg" => Ldarg,
    "starg" => Starg,
    "ldlocal" => Ldlocal,
    "stlocal" => Stlocal,
    "ldenv" => Ldenv,
    "stenv" => Stenv,
    "makeenv" => Makeenv,
    "makeclosure" => Makeclosure,
    "closureenv" => Closureenv,
    "closurecode" => Closurecode,
    "ldglobal" => Ldglobal,
    "stglobal" => Stglobal,
    "argc" => Argc,
    "argref" => Argref,
]);

impl Instruction {
    /// The [[instructions]] entries with `alias_of` in docs/slm32-v0.2.4.toml:
    /// each name is a whole instruction, with no operands.
    pub const ALIASES: &'static [(&'static str, Instruction)] = &[
        ("pushnil", Instruction::Pushspecial(Special::Nil)),
        ("pusht", Instruction::Pushspecial(Special::True)),
        ("pushunbound", Instruction::Pushspecial(Special::Unbound)),
        ("pusheof", Instruction::Pushspecial(Special::Eof)),
    ];

    /// The instruction an alias name stands for. Exact match; `None` when the
    /// name is not an alias.
    pub fn from_alias(name: &str) -> Option<Self> {
        Self::ALIASES
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, i)| i)
    }
}
