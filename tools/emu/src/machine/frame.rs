use isa::{Cause, Sysreg};

use crate::machine::Control;

use super::{ExecResult, Machine};

// ===== frames / env / closures / globals =====
impl Machine {
    pub(super) fn op_enter(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_ldarg(&mut self, n: u8) -> ExecResult {
        let n = n as u32;
        let fp = self.reg.read(Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        let argc = self.read_u32(fp + 12)?;
        if argc <= n {
            return self.trap(Cause::Bounds, false);
        }

        let addr = fp - 4 * (1 + n);
        let arg = self.read_u32(addr)?;

        self.push_stack(arg)?;

        Ok(Control::Next)
    }
    pub(super) fn op_starg(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_ldlocal(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_stlocal(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_ldenv(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_stenv(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_makeenv(&mut self, _n: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_makeclosure(&mut self, _addr: u16) -> ExecResult {
        todo!()
    }
    pub(super) fn op_closureenv(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_closurecode(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_ldglobal(&mut self, _n: u16) -> ExecResult {
        todo!()
    }
    pub(super) fn op_stglobal(&mut self, _n: u16) -> ExecResult {
        todo!()
    }
    pub(super) fn op_argc(&mut self) -> ExecResult {
        todo!()
    }
    pub(super) fn op_argref(&mut self) -> ExecResult {
        todo!()
    }
}
