use crate::memory::{BusContext, BusDevice};

#[derive(Default, Debug)]
pub struct Io {
    switch: u16,
    led: u16,
    hex: [u8; 6],
    current_task: u8,
    display_task: u8,
    swap_mark: [bool; 4],
    key: u8,
    handle_vblank: bool,
}

impl Io {
    pub(super) fn swap_mark(&self) -> [bool; 4] {
        self.swap_mark
    }
    pub(super) fn reset_swap_mark(&mut self) {
        self.swap_mark = [false, false, false, false];
    }
    pub(super) fn display_task(&self) -> u8 {
        self.display_task
    }
    pub(super) fn current_task(&self) -> u8 {
        self.current_task
    }
    pub(super) fn handle_vblank(&self) -> bool {
        self.handle_vblank
    }
    pub(super) fn register_vblank(&mut self) {
        self.handle_vblank = true;
    }
    pub(super) fn reset_handle_vblank(&mut self) {
        self.handle_vblank = false;
    }
}

impl BusDevice for Io {
    fn init() -> Self {
        Default::default()
    }
    fn read(&mut self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        let result = match addr {
            0 => self.switch as u32,
            1 => 0b11u32,
            18 => self.swap_mark[self.current_task as usize] as u32,
            2 | 4..=9 | 16 | 17 => {
                return Err(crate::error::EmuError::ReadWriteOnlyIo {
                    addr: addr * 4 + 0xFF00,
                });
            }
            _ => {
                return Err(crate::error::EmuError::AddrOutOfBound {
                    addr: addr * 4 + 0xFF00,
                });
            }
        };

        Ok(Some(result))
    }

    fn write(
        &mut self,
        addr: u32,
        _ctx: BusContext,
        value: u32,
    ) -> Result<(), crate::error::EmuError> {
        match addr {
            2 => self.led = value as u16 & 0x3FF,
            4..=9 => self.hex[addr as usize - 4] = value as u8,
            16 => self.current_task = value as u8 & 0b11,
            17 => self.display_task = value as u8 & 0b11,
            18 => self.swap_mark[self.current_task as usize] = true,
            0 | 1 => {
                return Err(crate::error::EmuError::WriteReadOnlyIo {
                    addr: addr * 4 + 0xFF00,
                });
            }
            _ => {
                return Err(crate::error::EmuError::AddrOutOfBound {
                    addr: addr * 4 + 0xFF00,
                });
            }
        }

        Ok(())
    }

    fn peek(&self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, crate::error::EmuError> {
        todo!()
    }
}
