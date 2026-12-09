use std::env;
use std::fs;

pub fn parse() -> Vec<u8> {
    let path = env::args().nth(1).expect("missing argument");
    let content = fs::read_to_string(path).expect("unable to read given .hex file");
    let prog = content
        .lines()
        .filter(|&line| !line.trim().starts_with("//"))
        .map(|line| line.split("//").next().unwrap().trim())
        .map(|hex| u32::from_str_radix(hex, 16).unwrap())
        .flat_map(|x| x.to_le_bytes());

    prog.collect()
}
