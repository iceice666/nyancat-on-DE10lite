use super::{Control, ExecResult, Machine};

// ===== control flow =====
impl Machine {
    pub(super) fn op_jmp(&mut self, target: u16) -> ExecResult {
        self.pc = target as u32;
        Ok(Control::Jumped)
    }
    pub(super) fn op_jmp_star(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_brnil(&mut self, _target: u16) -> ExecResult {
        todo!()
    }
    pub(super) fn op_brtrue(&mut self, _target: u16) -> ExecResult {
        todo!()
    }
    pub(super) fn op_call(&mut self, _target: u16, _argc: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_callc(&mut self, _argc: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_ret(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_tailcall(&mut self, _target: u16, _argc: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_tailcallc(&mut self, _argc: u8) -> ExecResult {
        todo!()
    }
}
