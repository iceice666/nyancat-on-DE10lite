//! Reads a 32-bit word as a tagged Lisp value, for the stack and memory
//! views. The encoding is the spec's (docs/slm32-v0.2.4.toml): the tag is
//! bits 2–0; FIXNUM, CHAR, CODE and SPECIAL keep their payload in bits 31–3;
//! CONS, OBJECT and CLOSURE are an 8-byte aligned address plus the tag.
//! A raw value (a return PC, an address from `rdreg`) reads as whatever its
//! low bits say, so the views always show the hex word too.

use isa::{Special, Tag};

/// What the word points to, when it is a pointer: (tag name, address).
pub fn pointer(word: u32) -> Option<(&'static str, u32)> {
    match Tag::new_with_raw_value(arbitrary_u3(word)) {
        Tag::Cons => Some(("cons", word & !7)),
        Tag::Object => Some(("object", word & !7)),
        Tag::Closure => Some(("closure", word & !7)),
        _ => None,
    }
}

/// A short text such as `fix 42`, `nil`, `cons @0x1230`, `code 0x0040`.
pub fn describe(word: u32) -> String {
    let payload = word >> 3;
    match Tag::new_with_raw_value(arbitrary_u3(word)) {
        Tag::Fixnum => format!("fix {}", (word as i32) >> 3),
        Tag::Cons => format!("cons @{:#x}", word & !7),
        Tag::Object => format!("object @{:#x}", word & !7),
        Tag::Closure => format!("closure @{:#x}", word & !7),
        Tag::Char => match char::from_u32(payload) {
            Some(c) if !c.is_control() => format!("char {c:?}"),
            _ => format!("char U+{payload:04X}"),
        },
        Tag::Code => format!("code {payload:#06x}"),
        Tag::Special => match u8::try_from(payload)
            .ok()
            .and_then(|v| Special::new_with_raw_value(v).ok())
        {
            Some(s) => s.name().to_string(),
            None => format!("special {payload:#x}"),
        },
        Tag::Reserved => "reserved tag".to_string(),
    }
}

/// The tag bits, in the 3-bit type `Tag::new_with_raw_value` takes.
fn arbitrary_u3(word: u32) -> arbitrary_int::u3 {
    arbitrary_int::u3::new((word & 7) as u8)
}
