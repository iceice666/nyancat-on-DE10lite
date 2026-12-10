use crate::memory::{BusContext, BusDevice};

#[derive(Debug)]
pub struct Framebuffer {
    task_side: [bool; 4],
    buffer: Box<[u32; 8 * 2400]>,
}

impl Framebuffer {
    fn calculate_side_index(&self, current_task: u8) -> (u8, u8) {
        let side = self.task_side[current_task as usize];

        let front = 2 * current_task + side as u8;
        let back = 2 * current_task + 1 - side as u8;

        (front, back)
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
        let (_, back) = self.calculate_side_index(current_task);
        let index = back as u32 * 2400 + addr;

        self.buffer[index as usize] = value;

        Ok(())
    }

    fn peek(&self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }
}

