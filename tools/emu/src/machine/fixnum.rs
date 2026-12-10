use super::{Control, ExecResult, Machine};
use isa::Cause;

// ===== fixnum arithmetic =====
impl Machine {
    pub(super) fn op_fxadd(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }
        let r = a.wrapping_add(b);

        let overflow = ((a ^ r) & (b ^ r)) >> 31 == 1;

        if overflow {
            self.trap(Cause::Overflow, false)
        } else {
            let _ = self.pop_stack()?;
            let _ = self.pop_stack()?;
            self.push_stack(r)?;
            Ok(Control::Next)
        }
    }
    pub(super) fn op_fxsub(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }
        let r = a.wrapping_sub(b);

        let overflow = ((a ^ b) & (a ^ r)) >> 31 == 1;

        if overflow {
            self.trap(Cause::Overflow, false)
        } else {
            let _ = self.pop_stack()?;
            let _ = self.pop_stack()?;
            self.push_stack(r)?;
            Ok(Control::Next)
        }
    }
    pub(super) fn op_fxeq(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;

        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;

        let value = if a == b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };

        self.push_stack(value)?;
        Ok(Control::Next)
    }
    pub(super) fn op_fxlt(&mut self) -> ExecResult {
        let b = self.stack_nth(1)? as i32;
        let a = self.stack_nth(2)? as i32;

        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;

        let value = if a < b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };

        self.push_stack(value)?;
        Ok(Control::Next)
    }
    pub(super) fn op_fxmul(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }
        let a = a as i32 as i64 >> 3;
        let b = b as i32 as i64 >> 3;
        let r = a * b;
        let overflow = !(-(1 << 28)..=(1 << 28) - 1).contains(&r);

        if overflow {
            self.trap(Cause::Overflow, false)
        } else {
            let _ = self.pop_stack()?;
            let _ = self.pop_stack()?;
            self.push_stack((r as u32) << 3)?;
            Ok(Control::Next)
        }
    }
    pub(super) fn op_fxdiv(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }
        let a = a as i32 >> 3;
        let b = b as i32 >> 3;
        if b == 0 {
            return self.trap(Cause::DivZero, false);
        }
        if a <= -(1 << 28) && b == -1 {
            return self.trap(Cause::Overflow, false);
        }
        let r = a / b;

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;
        self.push_stack((r as u32) << 3)?;
        Ok(Control::Next)
    }
    pub(super) fn op_fxmod(&mut self) -> ExecResult {
        let b = self.stack_nth(1)?;
        let a = self.stack_nth(2)?;
        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }
        let a = a as i32 >> 3;
        let b = b as i32 >> 3;
        if b == 0 {
            return self.trap(Cause::DivZero, false);
        }

        let r = a % b;

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;
        self.push_stack((r as u32) << 3)?;
        Ok(Control::Next)
    }
    pub(super) fn op_fxneg(&mut self) -> ExecResult {
        let a = self.stack_nth(1)? as i32;
        if a & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }
        let r = a.checked_neg();
        match r {
            Some(r) => {
                let _ = self.pop_stack()?;
                self.push_stack(r as u32)?
            }
            None => return self.trap(Cause::Overflow, false),
        }

        Ok(Control::Next)
    }
    pub(super) fn op_fxle(&mut self) -> ExecResult {
        let b = self.stack_nth(1)? as i32;
        let a = self.stack_nth(2)? as i32;

        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;

        let value = if a <= b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };

        self.push_stack(value)?;
        Ok(Control::Next)
    }
    pub(super) fn op_fxgt(&mut self) -> ExecResult {
        let b = self.stack_nth(1)? as i32;
        let a = self.stack_nth(2)? as i32;

        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;

        let value = if a > b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };

        self.push_stack(value)?;
        Ok(Control::Next)
    }
    pub(super) fn op_fxge(&mut self) -> ExecResult {
        let b = self.stack_nth(1)? as i32;
        let a = self.stack_nth(2)? as i32;

        if a & 0b111 != 0 || b & 0b111 != 0 {
            return self.trap(Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;

        let value = if a >= b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };

        self.push_stack(value)?;
        Ok(Control::Next)
    }
}
