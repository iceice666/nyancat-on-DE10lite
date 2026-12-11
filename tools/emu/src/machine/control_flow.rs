use crate::error::EmuError;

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
                what: crate::error::Misaligned::Sp,
                value: sp,
            });
        }
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        let env = self.reg.read(isa::Sysreg::Env)?;

        let metadata = [fp, env, pc + 4, argc as u32];
        self.mem.write_words(sp, &metadata)?;

        self.reg.write(isa::Sysreg::Fp, sp);
        self.reg.write(isa::Sysreg::Sp, sp + 16);
        self.pc = target as u32;

        Ok(Control::Jumped)
    }
    pub(super) fn op_callc(&mut self, argc: u8) -> ExecResult {
        let closure = self.stack_nth(1)?;
        if closure & 0b111 != 0b011 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let sp = self.reg.read(isa::Sysreg::Sp)?;
        if !sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Sp,
                value: sp,
            });
        }
        let [code, env] = *self.mem.read_words(closure & !7, 2)? else {
            unreachable!()
        };
        let old_fp = self.reg.read(isa::Sysreg::Fp)?;
        let old_env = self.reg.read(isa::Sysreg::Env)?;
        let new_fp = sp - 4;

        let metadata = [old_fp, old_env, self.pc + 4, argc as u32];
        self.mem.write_words(new_fp, &metadata)?;

        self.reg.write(isa::Sysreg::Fp, new_fp);
        self.reg.write(isa::Sysreg::Sp, new_fp + 16);
        self.reg.write(isa::Sysreg::Env, env);
        self.pc = code;

        Ok(Control::Jumped)
    }
    pub(super) fn op_ret(&mut self) -> ExecResult {
        let fp = self.reg.read(isa::Sysreg::Fp)?;
        if fp == 0 {
            return self.trap(isa::Cause::BadFrame, false);
        }
        if !fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
                value: fp,
            });
        }

        let result = self.stack_nth(1)?;
        let [old_fp, old_env, return_pc, argc] = *self.mem.read_words(fp, 4)? else {
            unreachable!()
        };

        let new_sp = fp - 4 * argc;

        self.mem.write_u32(new_sp, result)?;

        self.pc = return_pc;
        self.reg.write(isa::Sysreg::Sp, new_sp + 4);
        self.reg.write(isa::Sysreg::Fp, old_fp);
        self.reg.write(isa::Sysreg::Env, old_env);

        Ok(Control::Jumped)
    }
    pub(super) fn op_tailcall(&mut self, target: u16, argc: u8) -> ExecResult {
        let old_sp = self.reg.read(isa::Sysreg::Sp)?;
        if !old_sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Sp,
                value: old_sp,
            });
        }
        let old_fp = self.reg.read(isa::Sysreg::Fp)?;
        if old_fp == 0 {
            return Err(EmuError::NoFrame { fp: old_fp });
        }
        if !old_fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
                value: old_fp,
            });
        }
        //////////////////////////////////////////////////////////////////////

        let argc = argc as u32;

        let old_argc = self.mem.read_u32(old_fp + 12)?;
        let base = old_fp - 4 * old_argc;

        let new_arg_src = old_sp - 4 * argc;
        let new_fp = base + 4 * argc;
        let new_sp = new_fp + 16;

        let old_metadata = self.mem.read_words(old_fp, 3)?;
        let new_args = self.mem.read_words(new_arg_src, argc as usize)?;
        self.mem.write_words(base, &new_args)?;
        self.mem.write_words(new_fp, &old_metadata)?;
        self.mem.write_u32(new_fp + 12, argc)?;

        //////////////////////////////////////////////////////////////////////

        self.reg.write(isa::Sysreg::Sp, new_sp);
        self.reg.write(isa::Sysreg::Fp, new_fp);
        self.pc = target as u32;

        Ok(Control::Jumped)
    }
    pub(super) fn op_tailcallc(&mut self, argc: u8) -> ExecResult {
        let closure = self.stack_nth(1)?;
        if closure & 0b111 != 0b011 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let [code, env] = *self.mem.read_words(closure & !7, 2)? else {
            unreachable!()
        };
        let old_sp = self.reg.read(isa::Sysreg::Sp)?;
        if !old_sp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Sp,
                value: old_sp,
            });
        }
        let old_fp = self.reg.read(isa::Sysreg::Fp)?;
        if old_fp == 0 {
            return Err(EmuError::NoFrame { fp: old_fp });
        }
        if !old_fp.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: crate::error::Misaligned::Fp,
                value: old_fp,
            });
        }
        //////////////////////////////////////////////////////////////////////

        let argc = argc as u32;

        let old_argc = self.mem.read_u32(old_fp + 12)?;
        let base = old_fp - 4 * old_argc;

        let new_arg_src = old_sp - 4 - 4 * argc;
        let new_fp = base + 4 * argc;
        let new_sp = new_fp + 16;

        let old_metadata = self.mem.read_words(old_fp, 3)?;
        let new_args = self.mem.read_words(new_arg_src, argc as usize)?;
        self.mem.write_words(base, &new_args)?;
        self.mem.write_words(new_fp, &old_metadata)?;
        self.mem.write_u32(new_fp + 12, argc)?;

        //////////////////////////////////////////////////////////////////////

        self.reg.write(isa::Sysreg::Sp, new_sp);
        self.reg.write(isa::Sysreg::Fp, new_fp);
        self.reg.write(isa::Sysreg::Env, env);
        self.pc = code;

        Ok(Control::Jumped)
    }
}
