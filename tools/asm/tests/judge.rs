//! Judge: runs the assembler on every case in tests/cases/ and compares the
//! result with the hand-computed answer. What each case tests is in
//! tests/README.md.
//!
//! A case is a folder:
//!
//!   prog.asm          the program, when the case has one source file
//!   files             (optional) the source files, in order, split on
//!                     whitespace; when it exists, prog.asm is not used
//!   expected.hex      the words the assembler must write (success cases)
//!   expected.errors   one `file:line` per line: exactly the locations that
//!                     must start the lines of stderr (error cases)
//!   expected.mentions one `file:line` per line: each must appear somewhere in
//!                     stderr (error cases where the doc does not say which
//!                     line the message starts with, e.g. a duplicate label)
//!
//! A success case has expected.hex. An error case has expected.errors,
//! expected.mentions or both, and no expected.hex.
//!
//! The assembler runs as
//!
//!   asm -o <temporary file> <files...>
//!
//! with the case folder as the working directory, so the file names on the
//! command line are bare names like `prog.asm`. The assembler does not read
//! the spec file: the instruction encodings come from the hand-written `isa`
//! crate (decided 2026-12-11), so the answers here also check that crate
//! against docs/slm32-v0.2.4.toml.
//!
//! Success: exit code 0, and the output file holds exactly the words of
//! expected.hex. `//` comments and blank lines are ignored on both sides, so
//! the layout of the comments can change freely. Every other line must be one
//! 32-bit word, 8 hex digits; case does not matter.
//!
//! Error: exit code not 0, no output file, and the stderr locations match.
//! A location is one of the two error formats the assembler prints
//! (assembler.md, "檢查哪些錯誤"):
//!
//!   prog.asm:3: message           the assembler's own format: `file:line:`
//!                                 at the start of a stderr line
//!   ╭─[ prog.asm:3:17 ]           the first line of an ariadne report: the
//!                                 `file:line` before the column; `,-[` is
//!                                 the same line in ariadne's ASCII style
//!
//! Only the first line of an ariadne report counts. The `├─[ ... ]` lines
//! for other files in the same report are not locations of their own.
//! Color codes in stderr are removed before reading it. Line numbers count
//! from 1. The message text is not compared.
//!
//! Run all cases:      cargo test -p asm --test judge
//! Run some cases:     JUDGE_CASE=err_ cargo test -p asm --test judge
//!                     (runs every case whose folder name contains "err_")

use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// A case that runs longer than this is killed and counts as failed.
const TIMEOUT: Duration = Duration::from_secs(10);

struct Outcome {
    stderr: String,
    /// None when the process was killed by a signal or by the timeout.
    code: Option<i32>,
    timed_out: bool,
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn cases_dir() -> PathBuf {
    manifest_dir().join("tests").join("cases")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The source files of `case`, in the order they go on the command line.
fn source_files(case: &Path) -> Vec<String> {
    let list = case.join("files");
    if list.is_file() {
        read(&list).split_whitespace().map(String::from).collect()
    } else {
        vec!["prog.asm".to_string()]
    }
}

/// Where the assembler writes the .hex of `case`: a file in the system temp
/// directory, so no output is left in the repository.
fn out_path(case: &Path) -> PathBuf {
    let name = case.file_name().unwrap().to_string_lossy();
    std::env::temp_dir().join(format!("asm-judge-{}-{name}.hex", std::process::id()))
}

fn run(case: &Path, out: &Path) -> Outcome {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_asm"));
    cmd.arg("-o")
        .arg(out)
        .args(source_files(case))
        .current_dir(case)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().expect("cannot start the assembler");

    // Read stderr on its own thread, so a full pipe cannot block the assembler.
    let mut err_pipe = child.stderr.take().unwrap();
    let err_reader = thread::spawn(move || {
        let mut s = Vec::new();
        err_pipe.read_to_end(&mut s).ok();
        s
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait().expect("cannot wait for the assembler") {
            break status;
        }
        if start.elapsed() > TIMEOUT {
            timed_out = true;
            child.kill().ok();
            break child.wait().expect("cannot wait for the assembler");
        }
        thread::sleep(Duration::from_millis(5));
    };

    let stderr = String::from_utf8_lossy(&err_reader.join().unwrap()).into_owned();
    Outcome {
        stderr,
        code: if timed_out { None } else { status.code() },
        timed_out,
    }
}

/// The words of a .hex file, without `//` comments and blank lines.
/// Each word comes with the line number it was on, counted from 1.
/// Err names the first line that is not one 32-bit word.
fn hex_words(text: &str) -> Result<Vec<(usize, String)>, String> {
    let mut words = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let body = line.split("//").next().unwrap().trim();
        if body.is_empty() {
            continue;
        }
        if body.len() != 8 || !body.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!(
                "line {} is not one word of 8 hex digits: {line:?}",
                i + 1
            ));
        }
        words.push((i + 1, body.to_ascii_lowercase()));
    }
    Ok(words)
}

/// The `file:line` locations listed in an expected.errors or expected.mentions file.
fn location_list(path: &Path) -> Vec<String> {
    read(path)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// `text` without ANSI color codes (`ESC [ ... letter`), which ariadne writes.
fn strip_color(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.next() == Some('[') {
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Whether `file:num` looks like a location: a file name with no spaces and
/// a line number made of digits.
fn is_location(file: &str, num: &str) -> bool {
    !file.is_empty()
        && !file.contains(char::is_whitespace)
        && !num.is_empty()
        && num.chars().all(|c| c.is_ascii_digit())
}

/// The `file:line` of the first line of an ariadne report,
/// `╭─[ file:line:col ]` (or `,-[` in the ASCII style), if `line` is one.
fn ariadne_location(line: &str) -> Option<String> {
    let line = line.trim_start();
    let rest = line
        .strip_prefix("╭─[")
        .or_else(|| line.strip_prefix(",-["))?;
    let inside = rest.trim_start().split(']').next()?.trim_end();
    // `file:line:col`: the column is the last part, the line the one before it.
    let mut parts = inside.rsplitn(3, ':');
    let (Some(col), Some(num), Some(file)) = (parts.next(), parts.next(), parts.next()) else {
        return None;
    };
    (col.chars().all(|c| c.is_ascii_digit()) && is_location(file, num))
        .then(|| format!("{file}:{num}"))
}

/// The error locations in `stderr`: `file:line:` at the start of a line,
/// or the first line of an ariadne report. Other lines are ignored.
fn stderr_locations(stderr: &str) -> BTreeSet<String> {
    let stderr = strip_color(stderr);
    let mut found = BTreeSet::new();
    for line in stderr.lines() {
        if let Some(loc) = ariadne_location(line) {
            found.insert(loc);
            continue;
        }
        let mut parts = line.splitn(3, ':');
        let (Some(file), Some(num), Some(_rest)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if is_location(file, num) {
            found.insert(format!("{file}:{num}"));
        }
    }
    found
}

/// Whether `loc` appears in `stderr` with no digit right after it,
/// so `a.asm:3` does not match inside `a.asm:30`.
fn mentions(stderr: &str, loc: &str) -> bool {
    let stderr = strip_color(stderr);
    stderr.match_indices(loc).any(|(i, _)| {
        !stderr[i + loc.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    })
}

fn check_success(case: &Path, got: &Outcome, out: &Path, problems: &mut String) {
    if got.code != Some(0) {
        problems.push_str(&format!("  exit code: expected 0, actual {:?}\n", got.code));
    }
    let expected = hex_words(&read(&case.join("expected.hex")))
        .unwrap_or_else(|e| panic!("bad expected.hex in {}: {e}", case.display()));
    let actual_text = match fs::read_to_string(out) {
        Ok(t) => t,
        Err(_) => {
            problems.push_str("  the assembler wrote no output file\n");
            return;
        }
    };
    let actual = match hex_words(&actual_text) {
        Ok(w) => w,
        Err(e) => {
            problems.push_str(&format!("  output: {e}\n"));
            return;
        }
    };
    let first = (0..expected.len().max(actual.len()))
        .find(|&i| expected.get(i).map(|w| &w.1) != actual.get(i).map(|w| &w.1));
    if let Some(i) = first {
        let show = |w: Option<&(usize, String)>| match w {
            Some((line, word)) => format!("{word} (line {line})"),
            None => "(no word)".to_string(),
        };
        problems.push_str(&format!(
            "  {} words expected, {} written; first difference at address 0x{:08x}:\n    expected: {}\n    actual:   {}\n",
            expected.len(),
            actual.len(),
            4 * i,
            show(expected.get(i)),
            show(actual.get(i)),
        ));
        problems.push_str("  --- output file ---\n");
        problems.push_str(&actual_text);
    }
}

fn check_error(case: &Path, got: &Outcome, out: &Path, problems: &mut String) {
    if got.code == Some(0) {
        problems.push_str("  exit code: expected not 0, actual 0\n");
    }
    if out.exists() {
        problems.push_str("  the assembler wrote an output file, but there are errors\n");
    }
    let errors_file = case.join("expected.errors");
    if errors_file.is_file() {
        let expected: BTreeSet<String> = location_list(&errors_file).into_iter().collect();
        let actual = stderr_locations(&got.stderr);
        if expected != actual {
            let list = |s: &BTreeSet<String>| s.iter().cloned().collect::<Vec<_>>().join(" ");
            let missing: BTreeSet<_> = expected.difference(&actual).cloned().collect();
            let extra: BTreeSet<_> = actual.difference(&expected).cloned().collect();
            problems.push_str(&format!(
                "  error locations differ:\n    not reported:           {}\n    reported, not expected: {}\n",
                list(&missing),
                list(&extra),
            ));
        }
    }
    let mentions_file = case.join("expected.mentions");
    if mentions_file.is_file() {
        for loc in location_list(&mentions_file) {
            if !mentions(&got.stderr, &loc) {
                problems.push_str(&format!("  stderr does not mention {loc}\n"));
            }
        }
    }
}

fn check(case: &Path) -> Result<(), String> {
    let out = out_path(case);
    fs::remove_file(&out).ok(); // a file left by an earlier run must not count

    let got = run(case, &out);
    let mut problems = String::new();

    if got.timed_out {
        problems.push_str(&format!("  killed after {} s\n", TIMEOUT.as_secs()));
    } else if case.join("expected.hex").is_file() {
        check_success(case, &got, &out, &mut problems);
    } else {
        check_error(case, &got, &out, &mut problems);
    }
    fs::remove_file(&out).ok();

    if problems.is_empty() {
        return Ok(());
    }
    if !got.stderr.is_empty() {
        problems.push_str("  --- stderr ---\n");
        problems.push_str(&got.stderr);
    }
    Err(problems)
}

fn is_case(dir: &Path) -> bool {
    ["expected.hex", "expected.errors", "expected.mentions"]
        .iter()
        .any(|f| dir.join(f).is_file())
}

/// Checks that every case folder is well formed, so a typo in a case shows up
/// as a clear message instead of a confusing failure.
#[test]
fn cases_are_well_formed() {
    let mut bad = Vec::new();
    for entry in fs::read_dir(cases_dir()).expect("cannot list tests/cases") {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        if !is_case(&dir) {
            bad.push(format!(
                "{name}: no expected.hex, expected.errors or expected.mentions"
            ));
            continue;
        }
        let has_hex = dir.join("expected.hex").is_file();
        let has_err =
            dir.join("expected.errors").is_file() || dir.join("expected.mentions").is_file();
        if has_hex && has_err {
            bad.push(format!(
                "{name}: has both a success answer and an error answer"
            ));
        }
        if has_hex && let Err(e) = hex_words(&read(&dir.join("expected.hex"))) {
            bad.push(format!("{name}: expected.hex: {e}"));
        }
        let sources = source_files(&dir);
        for f in &sources {
            if !dir.join(f).is_file() {
                bad.push(format!("{name}: source file {f} is missing"));
            }
        }
        for answer in ["expected.errors", "expected.mentions"] {
            let path = dir.join(answer);
            if !path.is_file() {
                continue;
            }
            for loc in location_list(&path) {
                let ok = loc.split_once(':').is_some_and(|(file, num)| {
                    sources.iter().any(|s| s == file)
                        && !num.is_empty()
                        && num.chars().all(|c| c.is_ascii_digit())
                });
                if !ok {
                    bad.push(format!(
                        "{name}: {answer}: {loc:?} is not file:line of a source file"
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "badly formed cases:\n{}", bad.join("\n"));
}

#[test]
fn judge() {
    let filter = std::env::var("JUDGE_CASE").unwrap_or_default();
    let mut cases: Vec<PathBuf> = fs::read_dir(cases_dir())
        .expect("cannot list tests/cases")
        .map(|e| e.unwrap().path())
        .filter(|p| is_case(p))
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

/// The judge's own reading of stderr, on fixed text: both error formats,
/// color codes, and the lines that must not count as locations.
#[test]
fn stderr_locations_reads_both_formats() {
    let stderr = "\
prog.asm:3: `pc` is not a sysreg name
\x1b[31mError:\x1b[0m unexpected 'A'
   \x1b[38;5;246m╭\x1b[0m\x1b[38;5;246m─\x1b[0m\x1b[38;5;246m[\x1b[0m prog.asm:7:17 \x1b[38;5;246m]\x1b[0m
 7 │         .equ B, A
   ├─[ lib.asm:2:1 ]
Error: x
   ,-[ b.asm:12:5 ]
note: run with `RUST_BACKTRACE=1`
error: unexpected argument 'b.asm' found
";
    let got: Vec<_> = stderr_locations(stderr).into_iter().collect();
    assert_eq!(got, ["b.asm:12", "prog.asm:3", "prog.asm:7"]);
    assert!(mentions(stderr, "prog.asm:7"));
    assert!(!mentions(stderr, "prog.asm:1"));
}
