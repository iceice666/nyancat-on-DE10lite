use super::{Control, ExecResult, Machine};

// ===== misc =====
impl Machine {
    pub(super) fn op_nop(&mut self) -> ExecResult {
        Ok(Control::Next)
    }

    pub(super) fn op_halt(&mut self) -> ExecResult {
        println!("halt at {:#010x}", self.pc);

        self.print_register()?;

        Ok(Control::Halt)
    }
}
