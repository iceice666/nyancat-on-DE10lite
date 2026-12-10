use std::env;
use std::fs;
use std::process::ExitCode;

pub fn parse() -> Result<Vec<u32>, ExitCode> {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: <prog> <file.hex>");
        return Err(ExitCode::from(64));
    };
    let Ok(content) = fs::read_to_string(path) else {
        eprintln!("unable read file");
        return Err(ExitCode::from(64));
    };

    let mut prog = Vec::new();

    for line in content
        .lines()
        .filter(|&line| !line.trim().starts_with("//"))
    {
        let Some(hex) = line.split("//").next() else {
            unreachable!()
        };
        let Ok(value) = u32::from_str_radix(hex.trim(), 16) else {
            eprintln!("unable parse asm {line}");
            return Err(ExitCode::from(64));
        };

        prog.push(value);
    }

    Ok(prog)
}
