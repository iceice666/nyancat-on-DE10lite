pub mod asm;
mod pass1;
mod pass2;

use std::collections::HashMap;

pub use pass1::pass1;
pub use pass2::pass2;

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub lineno: usize,
    pub labels: Vec<String>,
    pub stat: Option<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Org { addr: u32 },
    Equ { ident: String, value: i64 },
    Word { values: Vec<Operand> },
    Inst { op: String, args: Vec<Operand> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Symbol(String),
    Number(i64),
}

#[derive(Default, Debug)]
pub struct Ctx {
    // ident -> (lineno, addr). only the first is valid
    pub labels: HashMap<String, Vec<(usize, u32)>>,
    // name -> (lineno, v). only the first is valid
    pub consts: HashMap<String, Vec<(usize, i64)>>,
}

/// One source file: its name and its parsed lines.
pub type Unit = (String, Vec<Line>);
