use crate::memory::{BusContext, BusDevice};

#[derive(Debug)]
pub struct Framebuffer {
    task_side: [bool; 4],
    pub buffer: Box<[u32; 8 * 2400]>,
}

impl Framebuffer {
    pub fn calculate_side_index(&self, current_task: usize) -> (u8, u8) {
        let side = self.task_side[current_task];

        let front = 2 * current_task as u8 + side as u8;
        let back = 2 * current_task as u8 + 1 - side as u8;

        (front, back)
    }

    pub(super) fn swap_task(&mut self, index: usize) {
        self.task_side[index] = !self.task_side[index];
    }

    pub fn readback_buffer(&self, index: usize) -> Box<[u32; 2400]> {
        let (front, _) = self.calculate_side_index(index);
        let start = front as usize * 2400;
        let buffer: Box<[u32]> = self.buffer[start..start + 2400].into();
        buffer.try_into().unwrap()
    }
}

impl BusDevice for Framebuffer {
    fn init() -> Self {
        Self {
            task_side: Default::default(),
            buffer: vec![0; 8 * 2400].into_boxed_slice().try_into().unwrap(),
        }
    }
    fn read(&mut self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        Err(crate::error::EmuError::ReadFrameBuffer {
            addr: (addr << 2) + 0x0010_0000,
        })
    }

    fn write(
        &mut self,
        addr: u32,
        ctx: BusContext,
        value: u32,
    ) -> Result<(), crate::error::EmuError> {
        let BusContext { current_task } = ctx;
        let (_, back) = self.calculate_side_index(current_task as usize);
        let index = back as u32 * 2400 + addr;

        self.buffer[index as usize] = value;

        Ok(())
    }

    fn peek(&self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }
}

