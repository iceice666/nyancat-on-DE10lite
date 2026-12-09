use super::{ExecResult, Machine};
use isa::{Cause, Sysreg};

// ===== system =====
impl Machine {
    pub(super) fn op_trap(&mut self, _cause: Cause) -> ExecResult {
        todo!()
    }
    pub(super) fn op_iret(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_rdreg(&mut self, _reg: Sysreg) -> ExecResult {
        todo!()
    }
    pub(super) fn op_wrreg(&mut self, _reg: Sysreg) -> ExecResult {
        todo!()
    }
    pub(super) fn op_in(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_out(&mut self) -> ExecResult {
        todo!()
    }
}
