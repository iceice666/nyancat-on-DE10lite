use crate::memory::{BusContext, BusDevice};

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
    fn read(&mut self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        Err(crate::error::EmuError::NoSdramData {
            addr: (addr << 2) + 0x0400_0000,
        })
    }

    fn write(
        &mut self,
        addr: u32,
        _ctx: BusContext,
        _value: u32,
    ) -> Result<(), crate::error::EmuError> {
        Err(crate::error::EmuError::WriteSdram {
            addr: (addr << 2) + 0x0400_0000,
        })
    }

    fn peek(&self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }
}
