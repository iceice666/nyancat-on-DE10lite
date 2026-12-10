use super::{Control, ExecResult, Machine};

// ===== misc =====
impl Machine {
    pub(super) fn op_nop(&mut self) -> ExecResult {
        Ok(Control::Next)
    }

    pub(super) fn op_halt(&mut self) -> ExecResult {
        crate::output::print_halt(self.pc);

        crate::output::print_final_state(self)?;

        Ok(Control::Halt)
    }
}
