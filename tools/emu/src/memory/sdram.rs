use crate::error::EmuError;
use crate::memory::{BusContext, BusDevice};

pub const SDRAM_BYTES: usize = 64 * 1024 * 1024;

/// Only loaded regions have data. The CPU and MAC both read the same words.
pub struct Sdram(Vec<Region>);

struct Region {
    first_word: usize,
    words: Vec<u32>,
}

impl Sdram {
    /// Replace the whole image, starting at 0x0400_0000.
    pub fn load(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        let mut image = Self::init();
        image.load_at(0, bytes)?;
        *self = image;
        Ok(())
    }

    /// Add a file at a byte offset, as in scripts/load_sdram.tcl.
    /// The last word is zero-padded and belongs to this file in full.
    pub fn load_at(&mut self, offset: usize, bytes: &[u8]) -> Result<(), &'static str> {
        if !offset.is_multiple_of(4) {
            return Err("SDRAM offset must be a multiple of 4 bytes");
        }
        if offset >= SDRAM_BYTES || bytes.len() > SDRAM_BYTES - offset {
            return Err("file does not fit in 64 MiB of SDRAM at this offset");
        }
        if bytes.is_empty() {
            return Ok(());
        }
        let first_word = offset / 4;
        let end = first_word + bytes.len().div_ceil(4);
        if self
            .0
            .iter()
            .any(|r| first_word < r.first_word + r.words.len() && r.first_word < end)
        {
            return Err("file overlaps another SDRAM image");
        }
        let words = bytes
            .chunks(4)
            .map(|chunk| {
                let mut word = [0; 4];
                word[..chunk.len()].copy_from_slice(chunk);
                u32::from_le_bytes(word)
            })
            .collect();
        self.0.push(Region { first_word, words });
        Ok(())
    }

    /// `addr` is the number of the word.
    pub(super) fn word(&self, addr: u32) -> Result<u32, EmuError> {
        self.0
            .iter()
            .find_map(|r| r.words.get((addr as usize).checked_sub(r.first_word)?))
            .copied()
            .ok_or(EmuError::NoSdramData {
                addr: (addr << 2) + 0x0400_0000,
            })
    }
}

impl BusDevice for Sdram {
    fn init() -> Self {
        Self(Vec::new())
    }

    fn read(&mut self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, EmuError> {
        self.word(addr).map(Some)
    }

    fn write(&mut self, addr: u32, _ctx: BusContext, _value: u32) -> Result<(), EmuError> {
        Err(EmuError::WriteSdram {
            addr: (addr << 2) + 0x0400_0000,
        })
    }

    fn peek(&self, addr: u32, _ctx: BusContext) -> Result<Option<u32>, EmuError> {
        self.word(addr).map(Some)
    }
}
