mod framebuffer;
mod io;
mod mainmemory;
mod sdram;

use framebuffer::Framebuffer;
use io::Io;
use mainmemory::Mainmemory;
use sdram::Sdram;

use crate::error::EmuError;

pub trait BusDevice {
    fn init() -> Self
    where
        Self: Sized;
    fn read(&mut self, addr: u32) -> Result<Option<u32>, EmuError>;
    fn write(&mut self, addr: u32) -> Result<&mut Option<u32>, EmuError>;
    fn peek(&self, addr: u32) -> Result<Option<u32>, EmuError>;
}

enum BusKind {
    Sdram,
    Framebuffer,
    Io,
    Mainmemory,
    Unmapped,
}

pub struct Mem {
    mainmemory: Mainmemory,
    io: Io,
    framebuffer: Framebuffer,
    sdram: Sdram,
}
impl Mem {
    pub(crate) fn bus_selector(
        &mut self,
        addr: u32,
    ) -> Result<(&mut dyn BusDevice, u32), EmuError> {
        let (kind, index) = if (0x0000_FF00..=0x0000_FFFF).contains(&addr) {
            (BusKind::Io, (addr - 0xFF00) / 4)
        } else if (addr >> 2) < mainmemory::MAIN_MEMORY_CELLS as u32 {
            (BusKind::Mainmemory, addr >> 2)
        } else if (0x0010_0000..=0x0010_257F).contains(&addr) {
            (BusKind::Framebuffer, (addr - 0x0010_0000) >> 2)
        } else if (0x0400_0000..=0x07FF_FFFF).contains(&addr) {
            (BusKind::Sdram, (addr - 0x0400_0000) >> 2)
        } else {
            (BusKind::Unmapped, 114514)
        };
        let device = match kind {
            BusKind::Sdram => (&mut self.sdram) as &mut dyn BusDevice,
            BusKind::Framebuffer => (&mut self.framebuffer) as &mut dyn BusDevice,
            BusKind::Io => (&mut self.io) as &mut dyn BusDevice,
            BusKind::Mainmemory => (&mut self.mainmemory) as &mut dyn BusDevice,
            BusKind::Unmapped => return Err(EmuError::AddrOutOfBound { addr }),
        };
        Ok((device, index))
    }
}

impl Mem {
    pub fn new() -> Self {
        Mem {
            mainmemory: Mainmemory::init(),
            io: Io::init(),
            framebuffer: Framebuffer::init(),
            sdram: Sdram::init(),
        }
    }

    pub fn write_words(&mut self, addr: u32, bytes: &[u32]) -> Result<(), EmuError> {
        (0..bytes.len()).try_for_each(|i| self.write_u32(addr + 4 * i as u32, bytes[i]))
    }

    pub fn read_u32(&mut self, addr: u32) -> Result<u32, EmuError> {
        let (device, index) = self.bus_selector(addr)?;

        match device.read(index)? {
            Some(v) => Ok(v),
            None => Err(EmuError::ReadUninitializedMemory { addr }),
        }
    }

    pub fn write_u32(&mut self, addr: u32, value: u32) -> Result<(), EmuError> {
        let (device, index) = self.bus_selector(addr)?;

        let cell = device.write(index)?;
        *cell = Some(value);

        Ok(())
    }
}
impl Default for Mem {
    fn default() -> Self {
        Self::new()
    }
}

