use crate::memory::BusDevice;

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

    fn read(&mut self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        let &cell = unsafe { (*self.0).get_unchecked(addr as usize) };

        Ok(cell)
    }

    fn write(&mut self, addr: u32, value: u32) -> Result<(), crate::error::EmuError> {
        let cell = unsafe { (*self.0).get_unchecked_mut(addr as usize) };
        *cell = Some(value);
        Ok(())
    }

    fn peek(&self, addr: u32) -> Result<Option<u32>, crate::error::EmuError> {
        let &cell = unsafe { (*self.0).get_unchecked(addr as usize) };

        Ok(cell)
    }
}
