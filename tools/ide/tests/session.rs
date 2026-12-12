//! Tests of the IDE's request handling, run on the computer with
//! `cargo test -p ide`. Each test sends the same JSON requests the page sends.
//! They check the debugger's own decisions (when to stop, what the views
//! read); what instructions do is the emulator's, checked by its judge.

use serde_json::{Value, json};

fn call(req: Value) -> Value {
    let answer: Value = serde_json::from_str(&ide::handle(&req.to_string())).unwrap();
    assert!(answer.get("error").is_none(), "{req} -> {answer}");
    answer
}

fn assemble_and_load(text: &str) -> Value {
    let asm = call(json!({ "cmd": "assemble", "files": [{ "name": "t.asm", "text": text }] }));
    assert_eq!(asm["ok"], true, "{asm}");
    call(json!({ "cmd": "load", "words": asm["words"], "labels": asm["labels"], "min": false }))
}

fn run(max: u64, until: Value) -> Value {
    call(json!({ "cmd": "run", "max": max, "until": until }))
}

fn label_addr(listing: &Value, name: &str) -> u64 {
    listing
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["labels"].as_array().unwrap().iter().any(|n| n == name))
        .unwrap_or_else(|| panic!("no label {name}"))["addr"]
        .as_u64()
        .unwrap()
}

const DEMO: &str = include_str!("../web/examples/demo.asm");

/// The demo prints sum(1..5) with `out`; the state lists them as FIXNUMs.
#[test]
fn demo_out_values() {
    assemble_and_load(DEMO);
    let r = run(2_000, Value::Null);
    let out: Vec<String> = r["state"]["out"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["desc"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(out, ["fix 1", "fix 3", "fix 6", "fix 10", "fix 15"]);
    assert_eq!(r["pause"], "budget");
}

/// A breakpoint stops before the instruction at its address, and "continue"
/// from it leaves it instead of stopping again at once.
#[test]
fn breakpoint_stops_and_continue_leaves_it() {
    let loaded = assemble_and_load(DEMO);
    let sum = label_addr(&loaded["listing"], "sum");
    call(json!({ "cmd": "breakpoints", "addrs": [sum] }));

    let r = run(10_000, Value::Null);
    assert_eq!(r["pause"], "breakpoint");
    assert_eq!(r["state"]["pc"], sum);
    assert_eq!(r["state"]["frames"].as_array().unwrap().len(), 1);

    // sum(1) calls sum(0): the next stop is one frame deeper.
    let r = run(10_000, Value::Null);
    assert_eq!(r["pause"], "breakpoint");
    assert_eq!(r["state"]["frames"].as_array().unwrap().len(), 2);
    assert_eq!(r["state"]["frames"][0]["function"], "sum");
}

/// "Step over" on a call: run until PC is the next instruction with the same
/// FP, so the whole recursion runs and its result is on the stack.
#[test]
fn step_over_runs_the_call() {
    let loaded = assemble_and_load(DEMO);
    let next_n = label_addr(&loaded["listing"], "next_n");
    call(json!({ "cmd": "breakpoints", "addrs": [next_n + 4] }));
    let r = run(10_000, Value::Null);
    let st = &r["state"];
    assert_eq!(st["at_call"], true, "{}", st["next"]);

    // Third time round n = 3; step over `call sum, 1` from there.
    run(10_000, Value::Null);
    let st = run(10_000, Value::Null)["state"].clone();
    let until = json!({ "pc": st["pc"].as_u64().unwrap() + 4, "fp": st["regs"][1]["value"] });
    call(json!({ "cmd": "breakpoints", "addrs": [] }));
    let r = run(100_000, until);
    assert_eq!(r["pause"], "reached");
    assert_eq!(r["state"]["stack"][0]["desc"], "fix 6");
    assert_eq!(r["state"]["stack"][1]["desc"], "fix 3");
}

/// "Step out": run until PC is the frame's return PC with FP back to the
/// saved FP.
#[test]
fn step_out_returns_to_caller() {
    let loaded = assemble_and_load(DEMO);
    let sum_more = label_addr(&loaded["listing"], "sum_more");
    call(json!({ "cmd": "breakpoints", "addrs": [sum_more] }));
    let st = run(10_000, Value::Null)["state"].clone();
    let f = &st["frames"][0];
    let until = json!({ "pc": f["return_pc"], "fp": f["saved_fp"] });
    call(json!({ "cmd": "breakpoints", "addrs": [] }));
    let r = run(100_000, until);
    assert_eq!(r["pause"], "reached");
    assert_eq!(r["state"]["pc"], f["return_pc"]);
    assert_eq!(r["state"]["frames"].as_array().unwrap().len(), 0);
    assert_eq!(r["state"]["pc_label"], "next_n+0x8");
}

/// The stack view marks the frame header and the argument.
#[test]
fn stack_notes() {
    let loaded = assemble_and_load(DEMO);
    let sum = label_addr(&loaded["listing"], "sum");
    call(json!({ "cmd": "breakpoints", "addrs": [sum] }));
    let st = run(10_000, Value::Null)["state"].clone();
    let notes: Vec<&str> = st["stack"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|w| w["note"].as_str())
        .collect();
    assert_eq!(
        notes,
        ["argc", "return PC", "saved ENV", "saved FP", "arg 0"]
    );
    // The header's raw words are not read as tagged values.
    let descs: Vec<&str> = st["stack"].as_array().unwrap()[..4]
        .iter()
        .map(|w| w["desc"].as_str().unwrap())
        .collect();
    assert_eq!(descs, ["raw 0x1", "next_n+0x8", "nil", "raw 0x0"]);
}

/// After `halt` the machine stays stopped and says where.
#[test]
fn halt_stops() {
    assemble_and_load("pushi 5\nhalt\n");
    let r = run(100, Value::Null);
    assert_eq!(r["pause"], "stopped");
    assert_eq!(r["state"]["stopped"]["kind"], "halt");
    assert_eq!(r["state"]["stopped"]["pc"], 4);
    assert_eq!(r["state"]["steps"], 2);
    assert_eq!(run(100, Value::Null)["pause"], "stopped");
}

/// A strict check of the emulator (here: running into memory that was never
/// written) stops with the emulator's own message.
#[test]
fn emulator_error_stops() {
    assemble_and_load("nop\n");
    let r = run(100, Value::Null);
    assert_eq!(r["state"]["stopped"]["kind"], "error");
    assert_eq!(r["state"]["stopped"]["pc"], 4);
}

/// Syntax errors come back with their place, without color codes.
#[test]
fn syntax_error_place() {
    let r = call(
        json!({ "cmd": "assemble", "files": [{ "name": "bad.asm", "text": "nop\npushi ,\n" }] }),
    );
    assert_eq!(r["ok"], false);
    let d = &r["diagnostics"][0];
    assert_eq!(d["file"], "bad.asm");
    assert_eq!(d["line"], 2);
    assert!(!d["text"].as_str().unwrap().contains('\u{1b}'));
}

/// Errors of pass1 / pass2 come back with file and line.
#[test]
fn semantic_error_place() {
    let r = call(
        json!({ "cmd": "assemble", "files": [{ "name": "u.asm", "text": "nop\njmp nowhere\n" }] }),
    );
    assert_eq!(r["ok"], false);
    assert_eq!(r["diagnostics"][0]["file"], "u.asm");
    assert_eq!(r["diagnostics"][0]["line"], 2);
}

/// The memory view reads main memory only; other regions come back empty.
#[test]
fn memory_regions() {
    assemble_and_load("pushi 1\nhalt\n");
    let r = call(json!({ "cmd": "mem", "addr": 0, "count": 3 }));
    assert_eq!(r["words"][0]["value"], 0x1000_0001);
    assert_eq!(r["words"][2]["value"], Value::Null);
    let r = call(json!({ "cmd": "mem", "addr": 0xFF00, "count": 1 }));
    assert_eq!(r["words"][0]["region"], "io");
    assert_eq!(r["words"][0]["value"], Value::Null);
}

/// A .hex with comments and blank lines reads as its words.
#[test]
fn hex_words() {
    assert_eq!(
        ide::parse_hex("// x\n1000000a  // a\n\n01000000\n").unwrap(),
        [0x1000_000a, 0x0100_0000]
    );
    assert!(ide::parse_hex("zz\n").is_err());
}

/// The inspector follows a cons pointer to its car and cdr, and an object
/// pointer to its header and payload.
#[test]
fn inspect_cons_and_object() {
    assemble_and_load(
        "        pushraw 0x4000\n        wrreg hp\n        pushraw 0x5000\n        wrreg hl\n\
         \x20       pushi 1\n        pushi 2\n        cons\n        alloc vector, 2\n        halt\n",
    );
    let st = run(100, Value::Null)["state"].clone();
    assert_eq!(st["stopped"]["kind"], "halt", "{}", st["stopped"]);
    let object = st["stack"][0]["value"].as_u64().unwrap();
    let pair = st["stack"][1]["value"].as_u64().unwrap();

    let r = call(json!({ "cmd": "inspect", "word": pair }));
    assert_eq!(r["kind"], "cons");
    assert_eq!(r["addr"], 0x4000);
    assert_eq!(r["fields"][0]["name"], "car");
    assert_eq!(r["fields"][0]["desc"], "fix 1");
    assert_eq!(r["fields"][1]["desc"], "fix 2");

    let r = call(json!({ "cmd": "inspect", "word": object }));
    assert_eq!(r["kind"], "object");
    assert_eq!(r["fields"][0]["name"], "header");
    assert!(
        r["fields"][0]["desc"]
            .as_str()
            .unwrap()
            .starts_with("vector,")
    );
    assert_eq!(r["fields"].as_array().unwrap().len(), 3);
}

/// With `min`, `out` traps UNIMPL like on the minimal CPU, so nothing is
/// printed and CAUSE says unimpl.
#[test]
fn min_out_traps() {
    let asm = call(json!({ "cmd": "assemble", "files": [{ "name": "m.asm",
        "text": "        pushnil\n        wrreg env\n        pushi 7\n        out\n        halt\n" }] }));
    call(json!({ "cmd": "load", "words": asm["words"], "labels": asm["labels"], "min": true }));
    let st = run(4, Value::Null)["state"].clone();
    assert_eq!(st["out_total"], 0);
    assert_eq!(st["cause_name"], "unimpl");
    assert_eq!(st["status"]["in_trap"], true);
}

/// The SW value set from the board panel is what the program reads at 0xFF00.
#[test]
fn switches_are_read() {
    assemble_and_load("        load_abs 0xFF00\n        halt\n");
    call(json!({ "cmd": "switch", "value": 0x2A5 }));
    let st = run(10, Value::Null)["state"].clone();
    assert_eq!(st["stopped"]["kind"], "halt");
    assert_eq!(st["stack"][0]["value"], 0x2A5);
    assert_eq!(st["io"]["switch"], 0x2A5);
}
