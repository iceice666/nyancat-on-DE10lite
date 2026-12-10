use super::{ExecResult, Machine};

// ===== raw memory =====
impl Machine {
    pub(super) fn op_load8(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_load16(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_load32(&mut self) -> ExecResult {
        let addr = self.stack_nth(1)?;
        if !addr.is_multiple_of(4) {
            return self.trap(isa::Cause::Alignment, false);
        }

        let value = self.mem.read_u32(addr)?;
        self.stack_nth_write(1, value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_store8(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_store16(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_store32(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        let addr = self.stack_nth(2)?;

        if !addr.is_multiple_of(4) {
            return self.trap(isa::Cause::Alignment, false);
        }

        self.mem.write_u32(addr, value)?;

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_load_abs(&mut self, addr: u16) -> ExecResult {
        if !addr.is_multiple_of(4) {
            return self.trap(isa::Cause::Alignment, false);
        }

        let value = self.mem.read_u32(addr as u32)?;
        self.push_stack(value)?;
        Ok(super::Control::Next)
    }
    pub(super) fn op_store_abs(&mut self, addr: u16) -> ExecResult {
        if !addr.is_multiple_of(4) {
            return self.trap(isa::Cause::Alignment, false);
        }

        let value = self.stack_nth(1)?;
        self.mem.write_u32(addr as u32, value)?;
        let _ = self.pop_stack()?;
        Ok(super::Control::Next)
    }
}
