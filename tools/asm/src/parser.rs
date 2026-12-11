pub mod asm;
mod pass1;
mod pass2;

use std::collections::HashMap;

use crate::parser::asm::Operand;

pub use pass1::pass1;
pub use pass2::pass2;

#[derive(Default, Debug)]
pub struct Ctx {
    // ident -> (lineno, addr). only the first is valid
    labels: HashMap<String, Vec<(usize, u32)>>,
    // name -> (lineno, v). only the first is valid
    consts: HashMap<String, Vec<(usize, Operand)>>,
}
