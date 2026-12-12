//! Tests of the text the views show: the disassembly and how a word reads
//! as a tagged value. Run with `cargo test -p ide`.

use ide::disasm::{LabelsAt, disassemble};
use ide::value::{describe, pointer};
use isa::Instruction as I;

/// Names come from the isa tables; an address operand shows its label when
/// one is there; a word that does not decode shows as `.word`.
#[test]
fn disassembly_names_and_labels() {
    let mut labels = LabelsAt::new();
    labels.insert(0x204, vec!["main".to_string()]);
    assert_eq!(disassemble(I::Jmp(0x204).encode(), &labels), "jmp main");
    assert_eq!(disassemble(I::Jmp(0x208).encode(), &labels), "jmp 0x0208");
    assert_eq!(disassemble(I::Pushi(-3).encode(), &labels), "pushi -3");
    assert_eq!(disassemble(I::Halt.encode(), &labels), "halt");
    assert_eq!(
        disassemble(I::Rdreg(isa::Sysreg::Cause).encode(), &labels),
        "rdreg cause"
    );
    assert_eq!(
        disassemble(
            I::Call {
                target: 0x204,
                argc: 2
            }
            .encode(),
            &labels
        ),
        "call main, 2"
    );
    assert!(disassemble(0xFF00_0000, &labels).starts_with(".word 0xff000000"));
}

/// The tag is bits 2–0 (spec [fields.tag]); FIXNUM is signed; T / NIL are
/// 0x0e / 0x06; CODE is `addr << 3 | 101`; pointers are address + tag.
#[test]
fn tagged_values() {
    assert_eq!(describe(42 << 3), "fix 42");
    assert_eq!(describe((-1i32 << 3) as u32), "fix -1");
    assert_eq!(describe(0x06), "nil");
    assert_eq!(describe(0x0e), "true");
    assert_eq!(describe((0x40 << 3) | 0b101), "code 0x0040");
    assert_eq!(describe(0x1230 | 0b001), "cons @0x1230");
    assert_eq!(describe((('a' as u32) << 3) | 0b100), "char 'a'");
    assert_eq!(pointer(0x1230 | 0b011), Some(("closure", 0x1230)));
    assert_eq!(pointer(42 << 3), None);
}
