use super::{Control, ExecResult, Machine};
use crate::error::{EmuError, Misaligned};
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
        let a = self.stack_nth(1)?;
        self.push_stack(a)?;

        Ok(Control::Next)
    }
    pub(super) fn op_drop(&mut self) -> ExecResult {
        self.pop_stack()?;
        Ok(Control::Next)
    }
    pub(super) fn op_swap(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        self.stack_nth_write(1, a)?;
        self.stack_nth_write(2, b)?;

        Ok(Control::Next)
    }
    pub(super) fn op_over(&mut self) -> ExecResult {
        let a = self.stack_nth(2)?;
        self.push_stack(a)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rot(&mut self) -> ExecResult {
        let c = self.stack_nth(1)?;
        let b = self.stack_nth(2)?;
        let a = self.stack_nth(3)?;
        self.stack_nth_write(1, a)?;
        self.stack_nth_write(2, c)?;
        self.stack_nth_write(3, b)?;

        Ok(Control::Next)
    }
    pub(super) fn op_pick(&mut self, n: u8) -> ExecResult {
        let value = self.stack_nth(1 + n as u32)?;
        self.push_stack(value)?;
        Ok(Control::Next)
    }
    pub(super) fn op_pushptr(&mut self, tag: Tag, addr: u16) -> ExecResult {
        if !matches!(tag, Tag::Cons | Tag::Object | Tag::Closure) {
            return Err(EmuError::BadPushptrTag { tag });
        }
        if !addr.is_multiple_of(8) {
            return Err(EmuError::MisalignedRegisterValue {
                what: Misaligned::Pushptr,
                value: addr as u32,
            });
        }

        let v = addr as u32 | u32::from(tag.raw_value());

        self.push_stack(v)?;

        Ok(Control::Next)
    }
}
