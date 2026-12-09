use super::{ExecResult, Machine};
use isa::Otype;

// ===== heap objects =====
impl Machine {
    pub(super) fn op_cons(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_car(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_cdr(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_rplaca(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_rplacd(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_alloc(&mut self, _otype: Otype, _len: u16) -> ExecResult {
        todo!()
    }
    pub(super) fn op_allocv(&mut self, _otype: Otype) -> ExecResult {
        todo!()
    }
    pub(super) fn op_objref(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_objset(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_objlen(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_objtype(&mut self) -> ExecResult {
        todo!()
    }
}
