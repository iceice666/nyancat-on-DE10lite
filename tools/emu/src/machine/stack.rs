use super::{Control, ExecResult, Machine};
use isa::{Special, Tag};

// ===== stack =====
impl Machine {
    pub(super) fn op_pushi(&mut self, v: i16) -> ExecResult {
        let v = (v as u32) << 3;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    pub(super) fn op_pushraw(&mut self, v: u16) -> ExecResult {
        let v = v as u32;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    pub(super) fn op_pushspecial(&mut self, s: Special) -> ExecResult {
        let v = ((s as u32) << 3) | 0b110;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    pub(super) fn op_pushcode(&mut self, addr: u16) -> ExecResult {
        let v = ((addr as u32) << 3) | 0b101;

        self.push_stack(v)?;

        Ok(Control::Next)
    }
    pub(super) fn op_dup(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_drop(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_swap(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_over(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_rot(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_pick(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_pushptr(&mut self, tag: Tag, addr: u16) -> ExecResult {
        let v = addr as u32 | u32::from(tag.raw_value());

        self.push_stack(v)?;

        Ok(Control::Next)
    }
}
