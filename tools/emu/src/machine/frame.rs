use crate::error::EmuError;
use isa::{Cause, Sysreg};

use crate::machine::Control;

use super::{ExecResult, Machine};

// ===== frames / env / closures / globals =====
impl Machine {
    pub(super) fn op_enter(&mut self, n: u8) -> ExecResult {
        let fp = self.reg.read(Sysreg::Fp)?;
        if fp == 0 {
            return Err(crate::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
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
            return Err(crate::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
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
            return Err(crate::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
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
            return Err(crate::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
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
            return Err(crate::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
                value: fp,
            });
        }
        let value = self.stack_nth(1)?;
        let addr = n as u32 * 4 + 16 + fp;
        let _ = self.pop_stack()?;
        self.mem.write_u32(addr, value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_ldenv(&mut self, n: u8) -> ExecResult {
        let env = self.reg.read(Sysreg::Env)?;
        if env & 0b111 != 0b010 {
            return self.trap(Cause::TypeError, false);
        }
        let header = self.mem.read_u32(env & !7)?;
        if header >> 24 != 5 {
            return Err(EmuError::EnvNotEnvironment { env });
        }
        if n as u32 >= header & 0xFFFF {
            return Err(EmuError::EnvSlotOutOfRange { slot: n });
        }
        let addr = (env & !7) + 4 + 4 * n as u32;
        let value = self.mem.read_u32(addr)?;
        self.push_stack(value)?;

        Ok(Control::Next)
    }
    pub(super) fn op_stenv(&mut self, n: u8) -> ExecResult {
        let env = self.reg.read(Sysreg::Env)?;
        if env & 0b111 != 0b010 {
            return self.trap(Cause::TypeError, false);
        }
        let header = self.mem.read_u32(env & !7)?;
        if header >> 24 != 5 {
            return Err(EmuError::EnvNotEnvironment { env });
        }
        if n as u32 >= header & 0xFFFF {
            return Err(EmuError::EnvSlotOutOfRange { slot: n });
        }
        let addr = (env & !7) + 4 + 4 * n as u32;
        let value = self.stack_nth(1)?;
        self.mem.write_u32(addr, value)?;
        let _ = self.pop_stack()?;

        Ok(Control::Next)
    }
    pub(super) fn op_makeenv(&mut self, n: u8) -> ExecResult {
        let hp = self.reg.read(isa::Sysreg::Hp)?;
        let hl = self.reg.read(isa::Sysreg::Hl)?;

        if !hp.is_multiple_of(8) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Hp,
                value: hp,
            });
        }

        let len = n as u32;
        let size = (4 * (1 + len) + 7) & !0b111;

        match hp.checked_add(size) {
            Some(v) if v > hl => return self.trap(isa::Cause::HeapFull, false),
            None => return self.trap(isa::Cause::HeapFull, false),
            _ => {}
        }

        let sp = self.reg.read(Sysreg::Sp)?;
        if !sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Sp,
                value: sp,
            });
        }

        let header = (5u32 << 24) | len;
        let env_start = sp - 4 * len;

        let envs = self.mem.read_words(env_start, len as usize)?;

        self.mem.write_u32(hp, header)?;
        self.mem.write_words(hp + 4, &envs)?;

        for _ in 0..len {
            self.pop_stack()?;
        }

        let heap_addr = hp | 0b010;
        self.push_stack(heap_addr)?;
        self.reg.write(isa::Sysreg::Hp, hp + size);

        /////////////////////////////////////////////////////////////////////

        Ok(super::Control::Next)
    }
    pub(super) fn op_makeclosure(&mut self, addr: u16) -> ExecResult {
        let env = self.stack_nth(1)?;

        if env != 0x06 {
            if env & 0b111 != 0b010 {
                return self.trap(Cause::TypeError, false);
            }
            let addr = env & !7;
            let header = self.mem.read_u32(addr)?;
            let ty = header >> 24;
            if ty != 5 {
                return Err(EmuError::ClosureEnvNotEnvironment { value: env });
            }
        }

        let hp = self.reg.read(isa::Sysreg::Hp)?;
        let hl = self.reg.read(isa::Sysreg::Hl)?;

        if !hp.is_multiple_of(8) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Hp,
                value: hp,
            });
        }

        match hp.checked_add(8) {
            Some(v) if v > hl => return self.trap(isa::Cause::HeapFull, false),
            None => return self.trap(isa::Cause::HeapFull, false),
            _ => {}
        }

        self.mem.write_words(hp, &[addr as u32, env])?;
        let heap_addr = hp | 0b011;

        self.stack_nth_write(1, heap_addr)?;

        self.reg.write(isa::Sysreg::Hp, hp + 8);

        Ok(super::Control::Next)
    }
    pub(super) fn op_closureenv(&mut self) -> ExecResult {
        let heap_addr = self.stack_nth(1)?;
        if heap_addr & 0b111 != 0b011 {
            return self.trap(isa::Cause::TypeError, false);
        }

        let heap_addr = heap_addr & !7;

        let value = self.mem.read_u32(heap_addr + 4)?;

        self.stack_nth_write(1, value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_closurecode(&mut self) -> ExecResult {
        let heap_addr = self.stack_nth(1)?;
        if heap_addr & 0b111 != 0b011 {
            return self.trap(isa::Cause::TypeError, false);
        }

        let heap_addr = heap_addr & !7;

        let value = self.mem.read_u32(heap_addr)?;

        self.stack_nth_write(1, value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_ldglobal(&mut self, n: u16) -> ExecResult {
        let gb = self.reg.read(Sysreg::Gb)?;
        if !gb.is_multiple_of(4) {
            return Err(crate::error::EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Gb,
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
            return Err(crate::error::EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Gb,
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
            return Err(crate::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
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
            return Err(crate::error::EmuError::NoFrame { fp });
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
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
