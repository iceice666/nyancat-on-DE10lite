use crate::memory::BusDevice;

pub struct Sdram(Box<[u32; 16_777_216]>);

impl BusDevice for Sdram {
    fn init() -> Self {
        Self(
            vec![114514; 16_777_216]
                .into_boxed_slice()
                .try_into()
                .unwrap(),
        )
    }
    fn read(&mut self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        Err(crate::error::EmuError::NoSdramData {
            addr: (addr << 2) + 0x0400_0000,
        })
    }

    fn write(&mut self, addr: u32) -> Result<&mut Option<u32>, crate::error::EmuError> {
        Err(crate::error::EmuError::WriteSdram {
            addr: (addr << 2) + 0x0400_0000,
        })
    }

    fn peek(&self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }
}
