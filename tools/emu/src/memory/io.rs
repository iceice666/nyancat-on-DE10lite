use crate::memory::BusDevice;

#[derive(Default, Debug)]
pub struct Io {
    switch: u8,
    led: u8,
    hex1: u8,
    hex2: u8,
    hex3: u8,
    hex4: u8,
    hex5: u8,
    hex6: u8,
    current_task: u8,
    rendering_task: u8,
}

impl BusDevice for Io {
    fn init() -> Self {
        Default::default()
    }
    fn read(&mut self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }

    fn write(&mut self, addr: u32) -> Result<&mut Option<u32>, crate::error::EmuError> {
        todo!()
    }

    fn peek(&self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }
}
