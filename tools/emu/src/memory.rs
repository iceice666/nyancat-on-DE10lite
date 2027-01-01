pub mod framebuffer;
pub mod io;
pub mod mainmemory;
pub mod sdram;

use framebuffer::Framebuffer;
use io::Io;
use mainmemory::Mainmemory;
use sdram::Sdram;

use crate::error::EmuError;

#[derive(Copy, Clone, Debug)]
pub struct BusContext {
    current_task: u8,
}

pub trait BusDevice {
    fn init() -> Self
    where
        Self: Sized;
    fn read(&mut self, addr: u32, ctx: BusContext) -> Result<Option<u32>, EmuError>;
    fn write(&mut self, addr: u32, ctx: BusContext, value: u32) -> Result<(), EmuError>;
    fn peek(&self, addr: u32, ctx: BusContext) -> Result<Option<u32>, EmuError>;
}

pub(crate) enum BusKind {
    Sdram,
    Framebuffer,
    Io,
    Mainmemory,
}

pub struct Mem {
    mainmemory: Mainmemory,
    pub io: Io,
    pub framebuffer: Framebuffer,
    pub sdram: Sdram,
}
impl Mem {
    pub(crate) fn bus_qualifier(&self, addr: u32) -> Result<(BusKind, u32), EmuError> {
        if (0x0000_FF00..=0x0000_FFFF).contains(&addr) {
            Ok((BusKind::Io, (addr - 0xFF00) / 4))
        } else if (addr >> 2) < mainmemory::MAIN_MEMORY_CELLS as u32 {
            Ok((BusKind::Mainmemory, addr >> 2))
        } else if (0x0010_0000..=0x0010_257F).contains(&addr) {
            Ok((BusKind::Framebuffer, (addr - 0x0010_0000) >> 2))
        } else if (0x0400_0000..=0x07FF_FFFF).contains(&addr) {
            Ok((BusKind::Sdram, (addr - 0x0400_0000) >> 2))
        } else {
            Err(EmuError::AddrOutOfBound { addr })
        }
    }

    pub(crate) fn borrow_device(&self, kind: BusKind) -> &dyn BusDevice {
        match kind {
            BusKind::Sdram => (&self.sdram) as &dyn BusDevice,
            BusKind::Framebuffer => (&self.framebuffer) as &dyn BusDevice,
            BusKind::Io => (&self.io) as &dyn BusDevice,
            BusKind::Mainmemory => (&self.mainmemory) as &dyn BusDevice,
        }
    }
    pub(crate) fn borrow_device_mut(&mut self, kind: BusKind) -> &mut dyn BusDevice {
        match kind {
            BusKind::Sdram => (&mut self.sdram) as &mut dyn BusDevice,
            BusKind::Framebuffer => (&mut self.framebuffer) as &mut dyn BusDevice,
            BusKind::Io => (&mut self.io) as &mut dyn BusDevice,
            BusKind::Mainmemory => (&mut self.mainmemory) as &mut dyn BusDevice,
        }
    }

    pub fn handle_vblank(&self) -> bool {
        self.io.handle_vblank()
    }

    pub fn reset_vblank(&mut self) {
        self.io.reset_handle_vblank();
    }

    pub fn trigger_vblank(&mut self) -> Option<Box<[u32; 2400]>> {
        // Register vblank event
        self.io.register_vblank();

        // Swap framebuffer
        let display_task = self.io.display_task();
        let swap_mark = self.io.swap_mark();

        let mut display_swapped = None;
        (0..swap_mark.len()).for_each(|i| {
            if swap_mark[i] {
                self.framebuffer.swap_task(i);
                if i as u8 == display_task {
                    display_swapped = Some(i);
                }
            }
        });
        self.io.reset_swap_mark();
        display_swapped.map(|index| self.framebuffer.readback_buffer(index))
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

    pub fn read_words(&mut self, addr: u32, count: usize) -> Result<Box<[u32]>, EmuError> {
        let v = (0..count as u32)
            .map(|i| self.read_u32(addr + 4 * i))
            .collect::<Result<Vec<u32>, EmuError>>()?;

        Ok(v.into_boxed_slice())
    }

    pub fn read_u32(&mut self, addr: u32) -> Result<u32, EmuError> {
        let (kind, index) = self.bus_qualifier(addr)?;
        let bus_ctx = BusContext {
            current_task: self.io.current_task(),
        };
        let device = self.borrow_device_mut(kind);

        match device.read(index, bus_ctx)? {
            Some(v) => Ok(v),
            None => Err(EmuError::ReadUninitializedMemory { addr }),
        }
    }

    pub fn write_u32(&mut self, addr: u32, value: u32) -> Result<(), EmuError> {
        let (kind, index) = self.bus_qualifier(addr)?;
        let bus_ctx = BusContext {
            current_task: self.io.current_task(),
        };
        let device = self.borrow_device_mut(kind);

        device.write(index, bus_ctx, value)?;

        Ok(())
    }
    pub fn peek_u32(&self, addr: u32) -> Result<u32, EmuError> {
        let (kind, index) = self.bus_qualifier(addr)?;
        let bus_ctx = BusContext {
            current_task: self.io.current_task(),
        };
        let device = self.borrow_device(kind);

        match device.peek(index, bus_ctx)? {
            Some(v) => Ok(v),
            None => Err(EmuError::ReadUninitializedMemory { addr }),
        }
    }
}
impl Default for Mem {
    fn default() -> Self {
        Self::new()
    }
}

