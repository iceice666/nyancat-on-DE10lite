//! Checks the hand-copied operand table in src/operands.rs against the spec
//! file docs/slm32-v0.2.4.toml, so a typo in the copy fails here.
//!
//! For every [[instructions]] entry: the same operands, in the same order,
//! with the same letter, type and accepts list. Aliases have no operands.

use isa::{Instruction, Opcode, OperandKind};
use toml::{Table, Value};

fn spec() -> Table {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/slm32-v0.2.4.toml");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    text.parse().expect("the spec file is not valid TOML")
}

/// One operand as (letter, type, accepts), all as the spec writes them.
type Written = (String, String, Option<Vec<String>>);

/// The operands of one spec entry; an entry without the key has none.
fn spec_operands(entry: &Table) -> Vec<Written> {
    let Some(list) = entry.get("operands") else {
        return Vec::new();
    };
    list.as_array()
        .expect("operands is an array")
        .iter()
        .map(|o| {
            let o = o.as_table().expect("an operand is a table");
            let accepts = o.get("accepts").map(|a| {
                a.as_array()
                    .expect("accepts is an array")
                    .iter()
                    .map(|v| v.as_str().unwrap().to_string())
                    .collect()
            });
            (
                o["letter"].as_str().unwrap().to_string(),
                o["type"].as_str().unwrap().to_string(),
                accepts,
            )
        })
        .collect()
}

/// The copied operands of one opcode, written the way the spec writes them.
fn copied_operands(op: Opcode) -> Vec<Written> {
    op.operands()
        .iter()
        .map(|o| match o.kind {
            OperandKind::Field(group) => (
                o.letter.to_string(),
                format!("fields.{}", group.name()),
                None,
            ),
            OperandKind::Number { ty, accepts } => (
                o.letter.to_string(),
                ty.name().to_string(),
                Some(accepts.iter().map(|a| a.name().to_string()).collect()),
            ),
        })
        .collect()
}

#[test]
fn operands_match_the_spec() {
    let spec = spec();
    let entries = spec["instructions"]
        .as_array()
        .expect("[[instructions]] is missing");
    let mut checked = 0;
    for entry in entries {
        let entry = entry.as_table().unwrap();
        let name = entry["name"].as_str().unwrap();
        let expected = spec_operands(entry);
        if entry.get("alias_of").and_then(Value::as_str).is_some() {
            assert!(expected.is_empty(), "alias {name} has operands in the spec");
            assert!(
                Instruction::from_alias(name).is_some(),
                "alias {name} is not copied"
            );
            continue;
        }
        let op = Opcode::from_name(name).unwrap_or_else(|| panic!("{name} is not copied"));
        assert_eq!(copied_operands(op), expected, "operands of {name}");
        checked += 1;
    }
    // Every opcode was compared, so no copied entry is left unchecked.
    assert_eq!(checked, Opcode::NAMES.len());
}

#[test]
fn operand_letters_are_in_the_pattern() {
    // Each operand's letter appears in the pattern, and the pattern has no
    // other letters, so the copy names every operand slot exactly once.
    let spec = spec();
    for entry in spec["instructions"].as_array().unwrap() {
        let entry = entry.as_table().unwrap();
        if entry.contains_key("alias_of") {
            continue;
        }
        let name = entry["name"].as_str().unwrap();
        let pattern = entry["pattern"].as_str().unwrap();
        let mut in_pattern: Vec<char> = pattern.chars().filter(char::is_ascii_alphabetic).collect();
        in_pattern.sort();
        in_pattern.dedup();
        let mut copied: Vec<char> = Opcode::from_name(name)
            .unwrap()
            .operands()
            .iter()
            .map(|o| o.letter)
            .collect();
        copied.sort();
        assert_eq!(copied, in_pattern, "letters of {name}");
    }
}
