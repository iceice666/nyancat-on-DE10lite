//! Checks the hand-copied name tables in src/names.rs against the spec file
//! docs/slm32-v0.2.4.toml, so a typo in the copy fails here.
//!
//! For each table: the same names, in the same order, with the same values
//! as the spec file; nothing missing and nothing extra. `name()` and
//! `from_name()` must agree with the table.

use isa::{Cause, Instruction, Opcode, Otype, Special, Sysreg, Tag};
use toml::{Table, Value};

fn spec() -> Table {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/slm32-v0.2.4.toml");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    text.parse().expect("the spec file is not valid TOML")
}

/// A bit string from the spec, such as "0110", as a number.
fn bits(s: &str) -> u8 {
    u8::from_str_radix(s, 2).unwrap_or_else(|e| panic!("bad bit string {s:?}: {e}"))
}

/// The names and values of [fields.<group>], in the order of the file.
fn field_group(spec: &Table, group: &str) -> Vec<(String, u8)> {
    spec["fields"][group]
        .as_table()
        .unwrap_or_else(|| panic!("[fields.{group}] is missing"))
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                bits(v.as_str().expect("field values are strings")),
            )
        })
        .collect()
}

fn instructions(spec: &Table) -> Vec<&Table> {
    spec["instructions"]
        .as_array()
        .expect("[[instructions]] is missing")
        .iter()
        .map(|v| v.as_table().expect("an [[instructions]] entry is a table"))
        .collect()
}

/// The 32 bits of an instruction pattern, without the spaces.
fn pattern(entry: &Table) -> String {
    entry["pattern"].as_str().unwrap().replace(' ', "")
}

/// Compares one copied table with the spec: same names, same order, same values;
/// then checks that `name` and `from_name` agree with the copied table.
fn check_table<T: Copy + PartialEq + std::fmt::Debug>(
    what: &str,
    copied: &[(&str, T)],
    value: impl Fn(T) -> u8,
    name: impl Fn(T) -> &'static str,
    from_name: impl Fn(&str) -> Option<T>,
    expected: &[(String, u8)],
) {
    let got: Vec<(String, u8)> = copied
        .iter()
        .map(|&(n, v)| (n.to_string(), value(v)))
        .collect();
    assert_eq!(got, expected, "{what}: the copy differs from the spec file");
    for &(n, v) in copied {
        assert_eq!(name(v), n, "{what}: name() of {v:?}");
        assert_eq!(from_name(n), Some(v), "{what}: from_name({n:?})");
    }
    assert_eq!(from_name("no_such_name"), None, "{what}");
}

#[test]
fn field_names_match_the_spec() {
    let spec = spec();
    check_table(
        "tag",
        Tag::NAMES,
        |t| t.raw_value().value(),
        Tag::name,
        Tag::from_name,
        &field_group(&spec, "tag"),
    );
    check_table(
        "special",
        Special::NAMES,
        |s| s.raw_value(),
        Special::name,
        Special::from_name,
        &field_group(&spec, "special"),
    );
    check_table(
        "otype",
        Otype::NAMES,
        |o| o.raw_value(),
        Otype::name,
        Otype::from_name,
        &field_group(&spec, "otype"),
    );
    check_table(
        "sysreg",
        Sysreg::NAMES,
        |r| r.raw_value().value(),
        Sysreg::name,
        Sysreg::from_name,
        &field_group(&spec, "sysreg"),
    );
    check_table(
        "cause",
        Cause::NAMES,
        |c| c.raw_value(),
        Cause::name,
        Cause::from_name,
        &field_group(&spec, "cause"),
    );
}

#[test]
fn instruction_names_match_the_spec() {
    let spec = spec();
    // Entries without alias_of: the name and the opcode (the first 8 bits).
    let expected: Vec<(String, u8)> = instructions(&spec)
        .into_iter()
        .filter(|e| !e.contains_key("alias_of"))
        .map(|e| {
            let name = e["name"].as_str().unwrap().to_string();
            (name, bits(&pattern(e)[..8]))
        })
        .collect();
    check_table(
        "opcode",
        Opcode::NAMES,
        |o| o.raw_value(),
        Opcode::name,
        Opcode::from_name,
        &expected,
    );
}

#[test]
fn aliases_match_the_spec() {
    let spec = spec();
    // Entries with alias_of: every bit of the pattern is fixed, so the
    // pattern is the whole machine word.
    let expected: Vec<(String, String, u32)> = instructions(&spec)
        .into_iter()
        .filter_map(|e| {
            let of = e.get("alias_of").and_then(Value::as_str)?;
            let word =
                u32::from_str_radix(&pattern(e), 2).expect("an alias pattern is all 0 and 1");
            Some((
                e["name"].as_str().unwrap().to_string(),
                of.to_string(),
                word,
            ))
        })
        .collect();
    let got: Vec<(String, String, u32)> = Instruction::ALIASES
        .iter()
        .map(|&(n, i)| (n.to_string(), i.opcode().name().to_string(), i.encode()))
        .collect();
    assert_eq!(got, expected, "the alias copy differs from the spec file");
    for &(n, i) in Instruction::ALIASES {
        assert_eq!(Instruction::from_alias(n), Some(i), "from_alias({n:?})");
    }
    assert_eq!(Instruction::from_alias("pushspecial"), None);
}

#[test]
fn opcode_and_alias_names_do_not_overlap() {
    for &(n, _) in Instruction::ALIASES {
        assert_eq!(
            Opcode::from_name(n),
            None,
            "{n} is both an alias and an opcode"
        );
    }
}

/// Checks that `TryFrom<String>` gives the same value as `from_name()` for
/// every name of the table, and gives the name back for a name not in it.
fn check_try_from<T>(table: &[(&str, T)], wrong: &str)
where
    T: Copy + PartialEq + std::fmt::Debug + TryFrom<String, Error = String>,
{
    for &(name, value) in table {
        assert_eq!(T::try_from(name.to_string()), Ok(value), "{name}");
    }
    assert_eq!(T::try_from(wrong.to_string()), Err(wrong.to_string()));
}

#[test]
fn try_from_string_matches_the_tables() {
    // Each wrong name is a name of another group, or the right name in upper case.
    check_try_from(Tag::NAMES, "nil");
    check_try_from(Special::NAMES, "cons");
    check_try_from(Otype::NAMES, "Vector");
    check_try_from(Sysreg::NAMES, "pc");
    check_try_from(Cause::NAMES, "status");
}
