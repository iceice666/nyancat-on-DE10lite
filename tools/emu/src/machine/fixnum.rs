use super::{Control, ExecResult, Machine};
use isa::{Cause, Special};

// ===== fixnum arithmetic =====
impl Machine {
    pub(super) fn op_fxadd(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        let r = a.wrapping_add(b);

        let overflow = ((a ^ r) & (b ^ r)) >> 31 == 1;

        if overflow {
            self.trap(Cause::Overflow, false)
        } else {
            let _ = self.pop_stack();
            let _ = self.pop_stack();
            self.push_stack(r)?;
            Ok(Control::Next)
        }
    }
    pub(super) fn op_fxsub(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        let r = a.wrapping_sub(b);

        let overflow = ((a ^ b) & (a ^ r)) >> 31 == 1;

        if overflow {
            self.trap(Cause::Overflow, false)
        } else {
            let _ = self.pop_stack();
            let _ = self.pop_stack();
            self.push_stack(r)?;
            Ok(Control::Next)
        }
    }
    pub(super) fn op_fxeq(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;

        let r = match a == b {
            true => Special::True,
            false => Special::Nil,
        };

        self.op_pushspecial(r)
    }
    pub(super) fn op_fxlt(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_fxmul(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_fxdiv(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_fxmod(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_fxneg(&mut self) -> ExecResult {
        let a = self.stack_nth(1)? as i32;
        let r = a.checked_neg();
        match r {
            Some(r) => {
                let _ = self.pop_stack();
                self.push_stack(r as u32)?
            }
            None => return self.trap(Cause::Overflow, false),
        }

        Ok(Control::Next)
    }
    pub(super) fn op_fxle(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_fxgt(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_fxge(&mut self) -> ExecResult {
        todo!()
    }
}
