use super::{ExecResult, Machine};
use isa::Tag;

// ===== conversion / tags =====
impl Machine {
    pub(super) fn op_rawfix(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        let signed_value = value as i32;

        if value != ((signed_value << 3) >> 3) as u32 {
            return self.trap(isa::Cause::Overflow, false);
        }

        let _ = self.pop_stack()?;
        let value = value << 3;
        self.push_stack(value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_codeaddr(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        if value & 0b111 != Tag::Code.raw_value().into() {
            return self.trap(isa::Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let value = value >> 3;
        self.push_stack(value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_fixraw(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        if value & 0b111 != Tag::Fixnum.raw_value().into() {
            return self.trap(isa::Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let value = (value) as i32 >> 3;
        self.push_stack(value as u32)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_eq(&mut self) -> ExecResult {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;

        let value = if a == b {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };

        self.push_stack(value)?;
        Ok(super::Control::Next)
    }
    pub(super) fn op_tagof(&mut self) -> ExecResult {
        let value = self.pop_stack()?;
        let value = (value & 0b111) << 3;
        self.push_stack(value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_ptraddr(&mut self) -> ExecResult {
        let value = self.stack_nth(1)?;
        let value_tag = value & 0b111;

        if value_tag != Tag::Cons.raw_value().into()
            && value_tag != Tag::Object.raw_value().into()
            && value_tag != Tag::Closure.raw_value().into()
        {
            return self.trap(isa::Cause::TypeError, false);
        }

        let _ = self.pop_stack()?;
        let value = value & (!0b111);
        self.push_stack(value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_settag(&mut self, tag: Tag) -> ExecResult {
        let value = self.pop_stack()?;
        let value = (value & (!0b111)) | tag.raw_value().value() as u32;
        self.push_stack(value)?;

        Ok(super::Control::Next)
    }
    pub(super) fn op_tagp(&mut self, tag: Tag) -> ExecResult {
        let a = self.pop_stack()?;

        let value = if (a & 0b111) == tag.raw_value().into() {
            (1 << 3) | 0b110
        } else {
            (0 << 3) | 0b110
        };

        self.push_stack(value)?;
        Ok(super::Control::Next)
    }
}
