//! Turns a machine word back into one line of assembly, for the IDE's
//! listing. Names come from the isa crate's tables (docs/slm32-v0.2.4.toml).
//! This is only for people to read; the assembler and emulator do not use it.

use std::collections::HashMap;

use isa::{DecodeError, Instruction as I};

/// Address -> label names, to show `jmp main` instead of `jmp 0x0204`.
pub type LabelsAt = HashMap<u32, Vec<String>>;

/// One line of assembly for `raw`. A word that does not decode is shown as
/// `.word 0x........` with the reason.
pub fn disassemble(raw: u32, labels: &LabelsAt) -> String {
    let inst = match I::decode(raw) {
        Ok(inst) => inst,
        Err(err) => return format!(".word {raw:#010x}    ; {}", reason(err)),
    };
    let name = inst.opcode().name();
    let addr = |a: u16| match labels.get(&(a as u32)).and_then(|names| names.first()) {
        Some(label) => label.clone(),
        None => format!("{a:#06x}"),
    };

    let operands = match inst {
        I::Trap(c) => c.name().to_string(),
        I::Rdreg(r) | I::Wrreg(r) => r.name().to_string(),
        I::Pushi(v) => v.to_string(),
        I::Pushraw(v) => format!("{v:#06x}"),
        I::Pushspecial(s) => s.name().to_string(),
        I::Pushcode(a) | I::Jmp(a) | I::Brnil(a) | I::Brtrue(a) | I::Makeclosure(a) => addr(a),
        I::LoadAbs(a) | I::StoreAbs(a) => addr(a),
        I::Pick(n) => n.to_string(),
        I::Pushptr { tag, addr: a } => format!("{}, {}", tag.name(), addr(a)),
        I::Settag(t) | I::Tagp(t) => t.name().to_string(),
        I::Call { target, argc } | I::Tailcall { target, argc } => {
            format!("{}, {argc}", addr(target))
        }
        I::Callc { argc } | I::Tailcallc { argc } => argc.to_string(),
        I::Alloc { otype, len } => format!("{}, {len}", otype.name()),
        I::Allocv(o) => o.name().to_string(),
        I::Enter(n)
        | I::Ldarg(n)
        | I::Starg(n)
        | I::Ldlocal(n)
        | I::Stlocal(n)
        | I::Ldenv(n)
        | I::Stenv(n)
        | I::Makeenv(n) => n.to_string(),
        I::Ldglobal(n) | I::Stglobal(n) => n.to_string(),
        _ => String::new(),
    };

    if operands.is_empty() {
        name.to_string()
    } else {
        format!("{name} {operands}")
    }
}

fn reason(err: DecodeError) -> String {
    match err {
        DecodeError::Unimpl { opcode } => {
            format!("opcode {opcode:#04x} is not in the spec (UNIMPL)")
        }
        DecodeError::ReservedSysreg { sysreg } => {
            format!("reserved sysreg {} (INVALID)", sysreg.value())
        }
        DecodeError::UnknownField { field, value } => {
            format!("unknown {field:?} value {value:#04x}").to_lowercase()
        }
    }
}

/// Whether `raw` is a `call` or `callc`, so "step over" runs until it returns.
pub fn is_call(raw: u32) -> bool {
    matches!(I::decode(raw), Ok(I::Call { .. } | I::Callc { .. }))
}

/// Whether `raw` is `out`.
pub fn is_out(raw: u32) -> bool {
    matches!(I::decode(raw), Ok(I::Out))
}
