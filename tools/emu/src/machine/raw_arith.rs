use crate::machine::Control;

use super::{ExecResult, Machine};

// ===== raw arithmetic =====
impl Machine {
    pub(super) fn op_radd(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = a.wrapping_add(b);
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rsub(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = a.wrapping_sub(b);
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rand(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = a & b;
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_ror(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = a | b;
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rxor(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = a ^ b;
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rnot(&mut self) -> ExecResult {
        let a = self.pop_stack()?;
        let value = !a;
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rshl(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = a << (b & 0b11111);
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rshr(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = a >> (b & 0b11111);
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rsar(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()? as i32;
        let value = a >> (b & 0b11111);
        self.push_stack(value as u32)?;

        Ok(Control::Next)
    }
    pub(super) fn op_req(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = if a == b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rult(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let value = if a < b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_rslt(&mut self) -> ExecResult {
        let b = self.pop_stack()? as i32;
        let a = self.pop_stack()? as i32;
        let value = if a < b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };
        self.push_stack(value)?;

        Ok(Control::Next)
    }
}
