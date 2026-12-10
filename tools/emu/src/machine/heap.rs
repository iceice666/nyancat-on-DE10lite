use super::{ExecResult, Machine};
use emu::error::EmuError;
use isa::Otype;

// ===== heap objects =====
impl Machine {
    pub(super) fn op_cons(&mut self) -> ExecResult {
        let hp = self.reg.read(isa::Sysreg::Hp)?;
        let hl = self.reg.read(isa::Sysreg::Hl)?;

        if !hp.is_multiple_of(8) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Hp,
                value: hp,
            });
        }

        match hp.checked_add(8) {
            Some(v) if v > hl => return self.trap(isa::Cause::HeapFull, false),
            None => return self.trap(isa::Cause::HeapFull, false),
            _ => {}
        }

        //////////////////////////////////////////////////////////////////////

        let cdr = self.stack_nth(1)?;
        let car = self.stack_nth(2)?;

        self.mem.write_words(hp, &[car, cdr])?;
        let heap_addr = hp | 0b001;

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;
        self.push_stack(heap_addr)?;

        self.reg.write(isa::Sysreg::Hp, hp + 8);

        Ok(super::Control::Next)
    }
    pub(super) fn op_car(&mut self) -> ExecResult {
        let heap_addr = self.stack_nth(1)?;
        if heap_addr & 0b111 != 0b001 {
            return self.trap(isa::Cause::TypeError, false);
        }

        let heap_addr = heap_addr & !7;

        let [value, _] = *self.mem.read_words(heap_addr, 2)? else {
            unreachable!()
        };

        self.stack_nth_write(1, value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_cdr(&mut self) -> ExecResult {
        let heap_addr = self.stack_nth(1)?;
        if heap_addr & 0b111 != 0b001 {
            return self.trap(isa::Cause::TypeError, false);
        }

        let heap_addr = heap_addr & !7;

        let [_, value] = *self.mem.read_words(heap_addr, 2)? else {
            unreachable!()
        };

        self.stack_nth_write(1, value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_rplaca(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        let pair = self.stack_nth(2)?;
        if pair & 0b111 != 0b001 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let heap_addr = pair & !7;

        self.mem.write_u32(heap_addr, value)?;
        let _ = self.pop_stack()?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_rplacd(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        let pair = self.stack_nth(2)?;
        if pair & 0b111 != 0b001 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let heap_addr = pair & !7;

        self.mem.write_u32(heap_addr + 4, value)?;
        let _ = self.pop_stack()?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_alloc(&mut self, otype: Otype, len: u16) -> ExecResult {
        let hp = self.reg.read(isa::Sysreg::Hp)?;
        let hl = self.reg.read(isa::Sysreg::Hl)?;

        if !hp.is_multiple_of(8) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Hp,
                value: hp,
            });
        }

        let len = len as u32;
        let size = (4 * (1 + len) + 7) & !0b111;

        match hp.checked_add(size) {
            Some(v) if v > hl => return self.trap(isa::Cause::HeapFull, false),
            None => return self.trap(isa::Cause::HeapFull, false),
            _ => {}
        }

        /////////////////////////////////////////////////////////////////////

        let header = ((otype.raw_value() as u32) << 24) | len;
        self.mem.write_u32(hp, header)?;
        let heap_addr = hp | 0b010;
        self.push_stack(heap_addr)?;
        self.reg.write(isa::Sysreg::Hp, hp + size);

        Ok(super::Control::Next)
    }
    pub(super) fn op_allocv(&mut self, otype: Otype) -> ExecResult {
        let hp = self.reg.read(isa::Sysreg::Hp)?;
        let hl = self.reg.read(isa::Sysreg::Hl)?;

        if !hp.is_multiple_of(8) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Hp,
                value: hp,
            });
        }

        let len = self.stack_nth(1)?;

        if len & 0b111 != 0b000 {
            return self.trap(isa::Cause::TypeError, false);
        }

        let len = (len >> 3) as i32;

        if !(0..=65535).contains(&len) {
            return self.trap(isa::Cause::Bounds, false);
        }
        let len = len as u32;
        let size = (4 * (1 + len) + 7) & !0b111;

        match hp.checked_add(size) {
            Some(v) if v > hl => return self.trap(isa::Cause::HeapFull, false),
            None => return self.trap(isa::Cause::HeapFull, false),
            _ => {}
        }

        /////////////////////////////////////////////////////////////////////

        let header = ((otype.raw_value() as u32) << 24) | len;
        self.mem.write_u32(hp, header)?;
        let heap_addr = hp | 0b010;
        self.stack_nth_write(1, heap_addr)?;
        self.reg.write(isa::Sysreg::Hp, hp + size);

        Ok(super::Control::Next)
    }
    pub(super) fn op_objref(&mut self) -> ExecResult {
        let index = self.stack_nth(1)?;
        let heap_addr = self.stack_nth(2)?;
        if heap_addr & 0b111 != 0b010 {
            return self.trap(isa::Cause::TypeError, false);
        }
        if index & 0b111 != 000 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let heap_addr = heap_addr & !7;
        let heap_obj = self.mem.read_u32(heap_addr)?;
        let length = heap_obj & 0xFFFF;
        if !(0..length as i32).contains(&(index as i32 >> 3)) {
            return self.trap(isa::Cause::Bounds, false);
        }
        let addr = (heap_addr & !7) + 4 + (index >> 1);

        let value = self.mem.read_u32(addr)?;
        let _ = self.pop_stack()?;
        self.stack_nth_write(1, value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_objset(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        let index = self.stack_nth(2)?;
        let heap_addr = self.stack_nth(3)?;
        if heap_addr & 0b111 != 0b010 {
            return self.trap(isa::Cause::TypeError, false);
        }
        if index & 0b111 != 000 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let heap_addr = heap_addr & !7;
        let heap_obj = self.mem.read_u32(heap_addr)?;
        let length = heap_obj & 0xFFFF;
        if !(0..length as i32).contains(&(index as i32 >> 3)) {
            return self.trap(isa::Cause::Bounds, false);
        }
        let addr = (heap_addr & !7) + 4 + (index >> 1);
        self.mem.write_u32(addr, value)?;

        let _ = self.pop_stack()?;
        let _ = self.pop_stack()?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_objlen(&mut self) -> ExecResult {
        let heap_addr = self.stack_nth(1)?;
        if heap_addr & 0b111 != 0b010 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let heap_addr = heap_addr & !7;
        let heap_obj = self.mem.read_u32(heap_addr)?;
        let length = (heap_obj & 0xFFFF) << 3;

        self.stack_nth_write(1, length)?;
        Ok(super::Control::Next)
    }
    pub(super) fn op_objtype(&mut self) -> ExecResult {
        let heap_addr = self.stack_nth(1)?;
        if heap_addr & 0b111 != 0b010 {
            return self.trap(isa::Cause::TypeError, false);
        }
        let heap_addr = heap_addr & !7;
        let heap_obj = self.mem.read_u32(heap_addr)?;
        let ty = heap_obj >> 24 << 3;

        self.stack_nth_write(1, ty)?;
        Ok(super::Control::Next)
    }
}
