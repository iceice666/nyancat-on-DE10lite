use emu::error::EmuError;
use isa::{Cause, Sysreg};

use crate::machine::Control;

use super::{ExecResult, Machine};

// ===== frames / env / closures / globals =====
impl Machine {
    pub(super) fn op_enter(&mut self, n: u8) -> ExecResult {
        let fp = self.reg.read(Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }
        for i in 0..n as u32 {
            let addr = i * 4 + 16 + fp;
            self.mem.write_u32(addr, 0b110)?;
        }

        let sp = fp + 16 + 4 * n as u32;
        self.reg.write(Sysreg::Sp, sp);

        Ok(Control::Next)
    }
    pub(super) fn op_ldarg(&mut self, n: u8) -> ExecResult {
        let n = n as u32;
        let fp = self.reg.read(Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }
        let argc = self.mem.read_u32(fp + 12)?;
        if argc <= n {
            return self.trap(Cause::Bounds, false);
        }

        let addr = fp - 4 * (1 + n);
        let arg = self.mem.read_u32(addr)?;

        self.push_stack(arg)?;

        Ok(Control::Next)
    }
    pub(super) fn op_starg(&mut self, n: u8) -> ExecResult {
        let n = n as u32;
        let fp = self.reg.read(Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }
        let argc = self.mem.read_u32(fp + 12)?;
        if argc <= n {
            return self.trap(Cause::Bounds, false);
        }

        let value = self.pop_stack()?;
        let addr = fp - 4 * (1 + n);
        self.mem.write_u32(addr, value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_ldlocal(&mut self, n: u8) -> ExecResult {
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }

        let addr = n as u32 * 4 + 16 + fp;
        let value = self.mem.read_u32(addr)?;

        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_stlocal(&mut self, n: u8) -> ExecResult {
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }
        let value = self.stack_nth(1)?;
        let addr = n as u32 * 4 + 16 + fp;
        let _ = self.pop_stack()?;
        self.mem.write_u32(addr, value)?;

        Ok(Control::Next)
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
    pub(super) fn op_ldglobal(&mut self, n: u16) -> ExecResult {
        let gb = self.reg.read(Sysreg::Gb)?;
        if !gb.is_multiple_of(4) {
            return Err(emu::error::EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Gb,
                value: gb,
            });
        }
        let addr = gb + 4 * n as u32;
        let value = self.mem.read_u32(addr)?;
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_stglobal(&mut self, n: u16) -> ExecResult {
        let gb = self.reg.read(Sysreg::Gb)?;
        if !gb.is_multiple_of(4) {
            return Err(emu::error::EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Gb,
                value: gb,
            });
        }
        let addr = gb + 4 * n as u32;
        let value = self.stack_nth(1)?;

        self.mem.write_u32(addr, value)?;
        let _ = self.pop_stack()?;

        Ok(Control::Next)
    }
    pub(super) fn op_argc(&mut self) -> ExecResult {
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }
        let argc = self.mem.read_u32(fp + 12)? << 3;
        self.push_stack(argc)?;

        Ok(Control::Next)
    }
    pub(super) fn op_argref(&mut self) -> ExecResult {
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        if fp == 0 {
            return Err(emu::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }

        let index = self.stack_nth(1)?;
        if index & 0b111 != 0b000 {
            return self.trap(Cause::TypeError, false);
        }
        let n = index >> 3;
        let argc = self.mem.read_u32(fp + 12)?;
        if argc <= n {
            return self.trap(Cause::Bounds, false);
        }
        let _ = self.pop_stack()?;
        let addr = fp - 4 * (1 + n);
        let value = self.mem.read_u32(addr)?;
        self.push_stack(value)?;
        Ok(Control::Next)
    }
}
