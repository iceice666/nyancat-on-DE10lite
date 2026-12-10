use emu::error::EmuError;

use super::{Control, ExecResult, Machine};

// ===== control flow =====
impl Machine {
    pub(super) fn op_jmp(&mut self, target: u16) -> ExecResult {
        self.pc = target as u32;
        Ok(Control::Jumped)
    }
    pub(super) fn op_jmp_star(&mut self) -> ExecResult {
        let value = self.pop_stack()?;
        self.pc = value;
        Ok(Control::Jumped)
    }
    pub(super) fn op_brnil(&mut self, target: u16) -> ExecResult {
        let value = self.pop_stack()?;
        if value == 0b110 {
            self.pc = target as u32;
            Ok(Control::Jumped)
        } else {
            Ok(Control::Next)
        }
    }
    pub(super) fn op_brtrue(&mut self, target: u16) -> ExecResult {
        let value = self.pop_stack()?;
        if value != 0b110 {
            self.pc = target as u32;
            Ok(Control::Jumped)
        } else {
            Ok(Control::Next)
        }
    }
    pub(super) fn op_call(&mut self, target: u16, argc: u8) -> ExecResult {
        let pc = self.pc;
        let sp = self.reg.read(isa::Sysreg::Sp)?;
        if !sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Sp,
                value: sp,
            });
        }
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        let env = self.reg.read(isa::Sysreg::Env)?;

        self.mem.write_u32(sp, fp)?;
        self.mem.write_u32(sp + 4, env)?;
        self.mem.write_u32(sp + 8, pc + 4)?;
        self.mem.write_u32(sp + 12, argc as u32)?;

        self.reg.write(isa::Sysreg::Fp, sp);
        self.reg.write(isa::Sysreg::Sp, sp + 16);
        self.pc = target as u32;

        Ok(Control::Jumped)
    }
    pub(super) fn op_callc(&mut self, _argc: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_ret(&mut self) -> ExecResult {
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        if fp == 0 {
            return self.trap(isa::Cause::BadFrame, false);
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Fp,
                value: fp,
            });
        }

        let result = self.stack_nth(1)?;
        let old_fp = self.mem.read_u32(fp)?;
        let old_env = self.mem.read_u32(fp + 4)?;
        let return_pc = self.mem.read_u32(fp + 8)?;
        let argc = self.mem.read_u32(fp + 12)?;

        let new_sp = fp - 4 * argc;

        self.mem.write_u32(new_sp, result)?;

        self.pc = return_pc;
        self.reg.write(isa::Sysreg::Sp, new_sp + 4);
        self.reg.write(isa::Sysreg::Fp, old_fp);
        self.reg.write(isa::Sysreg::Env, old_env);

        Ok(Control::Jumped)
    }
    pub(super) fn op_tailcall(&mut self, _target: u16, _argc: u8) -> ExecResult {
        todo!()
    }
    pub(super) fn op_tailcallc(&mut self, _argc: u8) -> ExecResult {
        todo!()
    }
}
