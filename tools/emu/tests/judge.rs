//! Judge: runs the emulator on every case in tests/cases/ and compares the result
//! with the hand-computed answer.
//!
//! A case is a folder:
//!
//!   prog.hex       the program, in $readmemh format (left out only by
//!                  input_missing_file)
//!   expected.out   the exact stdout the emulator must print
//!   expected.code  the exit code the emulator must return
//!   args           (optional) extra command-line arguments, split on whitespace
//!   expected.trace (optional) the exact per-instruction trace the emulator must
//!                  write; when it exists, the emulator also gets
//!                  `--trace <temporary file>` and that file is compared
//!
//! The emulator runs as `emu [args...] [--max-steps N] [--trace <file>] <path to
//! prog.hex>`, with the case folder as the working directory. `--max-steps` is
//! DEFAULT_MAX_STEPS unless the case's args already set it. The output format and exit codes
//! are in docs/emulator.md, section 「終端機的輸出」; the trace format is in the
//! section 「和 CPU 比對」.
//!
//! Run all cases:      cargo test -p emu --test judge
//! Run some cases:     JUDGE_CASE=trap cargo test -p emu --test judge
//!                     (runs every case whose folder name contains "trap")

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// A case that runs longer than this is killed and counts as failed.
/// The cases are small, so this only catches an emulator stuck in a loop.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The step limit judge gives every case whose args do not set one, so that a
/// case stuck in a loop stops with "step limit at" and its final state instead
/// of only timing out. The debug build runs about 2 million instructions a
/// second, so this stops well before TIMEOUT; every case is far shorter.
const DEFAULT_MAX_STEPS: u64 = 5_000_000;

struct Outcome {
    stdout: String,
    stderr: String,
    /// None when the process was killed by a signal or by the timeout.
    code: Option<i32>,
    timed_out: bool,
}

fn cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("cases")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn run(case: &Path, trace: Option<&Path>) -> Outcome {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_emu"));
    let args_file = case.join("args");
    let args: Vec<String> = if args_file.exists() {
        read(&args_file)
            .split_whitespace()
            .map(String::from)
            .collect()
    } else {
        Vec::new()
    };
    let sets_limit = args
        .iter()
        .any(|a| a == "--max-steps" || a == "-m" || a.starts_with("--max-steps="));
    cmd.args(&args);
    if !sets_limit {
        cmd.arg("--max-steps").arg(DEFAULT_MAX_STEPS.to_string());
    }
    if let Some(trace) = trace {
        cmd.arg("--trace").arg(trace);
    }
    cmd.arg(case.join("prog.hex"))
        .current_dir(case)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().expect("cannot start the emulator");

    // Read both pipes on their own threads, so a full pipe cannot block the emulator.
    let mut out_pipe = child.stdout.take().unwrap();
    let mut err_pipe = child.stderr.take().unwrap();
    let out_reader = thread::spawn(move || {
        let mut s = Vec::new();
        out_pipe.read_to_end(&mut s).ok();
        s
    });
    let err_reader = thread::spawn(move || {
        let mut s = Vec::new();
        err_pipe.read_to_end(&mut s).ok();
        s
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait().expect("cannot wait for the emulator") {
            break status;
        }
        if start.elapsed() > TIMEOUT {
            timed_out = true;
            child.kill().ok();
            break child.wait().expect("cannot wait for the emulator");
        }
        thread::sleep(Duration::from_millis(5));
    };

    let stdout = String::from_utf8_lossy(&out_reader.join().unwrap()).into_owned();
    let stderr = String::from_utf8_lossy(&err_reader.join().unwrap()).into_owned();
    Outcome {
        stdout,
        stderr,
        code: if timed_out { None } else { status.code() },
        timed_out,
    }
}

/// Describes how `actual` differs from `expected`, starting at the first line that differs.
/// `what` names the output being compared, e.g. "stdout" or "trace".
fn describe_diff(what: &str, expected: &str, actual: &str) -> String {
    let exp: Vec<&str> = expected.lines().collect();
    let act: Vec<&str> = actual.lines().collect();
    let first = (0..exp.len().max(act.len()))
        .find(|&i| exp.get(i) != act.get(i))
        .unwrap_or(0);
    let show = |v: Option<&&str>| match v {
        Some(s) => format!("{s:?}"),
        None => "(no line)".to_string(),
    };
    let mut msg = format!(
        "  {what}: first difference at line {}:\n    expected: {}\n    actual:   {}\n",
        first + 1,
        show(exp.get(first)),
        show(act.get(first)),
    );
    if exp.len() == act.len() && expected.ends_with('\n') != actual.ends_with('\n') {
        msg = format!("  {what}: only the final newline differs\n");
    }
    msg.push_str(&format!("  --- expected {what} ---\n"));
    msg.push_str(expected);
    msg.push_str(&format!("  --- actual {what} ---\n"));
    msg.push_str(actual);
    msg
}

/// Where the emulator writes the trace of `case`: a file in the system temp
/// directory, so no trace is left in the repository.
fn trace_path(case: &Path) -> PathBuf {
    let name = case.file_name().unwrap().to_string_lossy();
    std::env::temp_dir().join(format!("emu-judge-{}-{name}.trace", std::process::id()))
}

fn check(case: &Path) -> Result<(), String> {
    let expected_out = read(&case.join("expected.out"));
    let expected_code: i32 = read(&case.join("expected.code"))
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("bad expected.code in {}: {e}", case.display()));

    let expected_trace_file = case.join("expected.trace");
    let trace = expected_trace_file.is_file().then(|| trace_path(case));
    if let Some(trace) = &trace {
        fs::remove_file(trace).ok(); // a file left by an earlier run must not count
    }

    let got = run(case, trace.as_deref());
    let mut problems = String::new();

    if got.timed_out {
        problems.push_str(&format!("  killed after {} s\n", TIMEOUT.as_secs()));
    } else if got.code != Some(expected_code) {
        let code = got
            .code
            .map_or("killed by a signal".to_string(), |c| c.to_string());
        problems.push_str(&format!(
            "  exit code: expected {expected_code}, actual {code}\n"
        ));
    }
    if got.stdout != expected_out {
        problems.push_str(&describe_diff("stdout", &expected_out, &got.stdout));
    }
    if let Some(trace) = &trace {
        let expected_trace = read(&expected_trace_file);
        match fs::read_to_string(trace) {
            Ok(actual) if actual == expected_trace => {}
            Ok(actual) => problems.push_str(&describe_diff("trace", &expected_trace, &actual)),
            Err(_) => problems.push_str("  trace: the emulator wrote no trace file\n"),
        }
        fs::remove_file(trace).ok();
    }
    if problems.is_empty() {
        return Ok(());
    }
    if !got.stderr.is_empty() {
        problems.push_str("  --- stderr ---\n");
        problems.push_str(&got.stderr);
    }
    Err(problems)
}

#[test]
fn judge() {
    let filter = std::env::var("JUDGE_CASE").unwrap_or_default();
    let mut cases: Vec<PathBuf> = fs::read_dir(cases_dir())
        .expect("cannot list tests/cases")
        .map(|e| e.unwrap().path())
        // A case is any folder with an answer. prog.hex may be missing on
        // purpose (input_missing_file tests that the emulator reports it).
        .filter(|p| p.join("expected.code").is_file())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .contains(filter.as_str())
        })
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "no case matches JUDGE_CASE={filter:?}");

    let mut failed = Vec::new();
    for case in &cases {
        let name = case.file_name().unwrap().to_string_lossy().into_owned();
        match check(case) {
            Ok(()) => println!("pass  {name}"),
            Err(why) => {
                println!("FAIL  {name}\n{why}");
                failed.push(name);
            }
        }
    }
    println!(
        "{} passed, {} failed",
        cases.len() - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}
