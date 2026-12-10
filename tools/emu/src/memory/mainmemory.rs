use crate::memory::{BusContext, BusDevice};

pub const MAIN_MEMORY_CELLS: usize = 96 * 1024 / size_of::<u32>();
pub struct Mainmemory(Box<[Option<u32>; MAIN_MEMORY_CELLS]>);
impl BusDevice for Mainmemory {
    fn init() -> Self {
        Self(
            vec![None; MAIN_MEMORY_CELLS]
                .into_boxed_slice()
                .try_into()
                .unwrap(),
        )
    }

    fn read(&mut self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        let cell = (*self.0)[addr as usize];
        Ok(cell)
    }

    fn write(
        &mut self,
        addr: u32,
        _ctx: BusContext,
        value: u32,
    ) -> Result<(), crate::error::EmuError> {
        (*self.0)[addr as usize] = Some(value);
        Ok(())
    }

    fn peek(&self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        let cell = (*self.0)[addr as usize];
        Ok(cell)
    }
}
