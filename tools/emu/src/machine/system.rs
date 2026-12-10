use super::{ExecResult, Machine};
use isa::{Cause, Sysreg};

// ===== system =====
impl Machine {
    pub(super) fn op_trap(&mut self, cause: Cause) -> ExecResult {
        self.trap(cause, true)
    }
    pub(super) fn op_iret(&mut self) -> ExecResult {
        let pc = self.reg.read(Sysreg::Epc)?;
        let status = self.reg.read(Sysreg::Status)?;

        let new_status = status & 0b01u32;
        self.pc = pc;
        self.reg.write(Sysreg::Status, new_status);
        Ok(super::Control::Jumped)
    }
    pub(super) fn op_rdreg(&mut self, reg: Sysreg) -> ExecResult {
        let value = self.reg.read(reg)?;
        self.push_stack(value)?;
        Ok(super::Control::Next)
    }
    pub(super) fn op_wrreg(&mut self, reg: Sysreg) -> ExecResult {
        let value = self.stack_nth(1)?;

        let new_value = match reg {
            Sysreg::Tvec => {
                return self.trap(Cause::Invalid, false);
            }
            Sysreg::Status => {
                let status = self.reg.read(reg)?;
                let b = value & 1u32;
                (status & !1) | b
            }
            _ => value,
        };

        let _ = self.pop_stack()?;
        self.reg.write(reg, new_value);

        Ok(super::Control::Next)
    }
    pub(super) fn op_in(&mut self) -> ExecResult {
        self.trap(Cause::Unimpl, false)
    }
    pub(super) fn op_out(&mut self) -> ExecResult {
        let value = self.pop_stack()?;

        crate::output::print_out(value);

        Ok(crate::machine::Control::Next)
    }
}
