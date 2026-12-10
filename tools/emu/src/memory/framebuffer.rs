use crate::memory::BusDevice;

#[derive(Debug)]
pub struct Framebuffer {
    task_side: (bool, bool, bool, bool),
    buffer: Box<[u32; 8 * 2400]>,
}
impl BusDevice for Framebuffer {
    fn init() -> Self {
        Self {
            task_side: Default::default(),
            buffer: vec![114514; 8 * 2400]
                .into_boxed_slice()
                .try_into()
                .unwrap(),
        }
    }
    fn read(&mut self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        Err(crate::error::EmuError::ReadFrameBuffer {
            addr: (addr << 2) + 0x0010_0000,
        })
    }

    fn write(&mut self, addr: u32) -> Result<&mut Option<u32>, crate::error::EmuError> {
        todo!()
    }

    fn peek(&self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }
}

