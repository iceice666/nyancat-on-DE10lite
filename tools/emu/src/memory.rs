use crate::error::EmuError;

pub const N: usize = 96 * 1024 / size_of::<u8>();

pub struct Mem(Box<[Option<u8>; N]>);
impl Mem {
    pub fn new() -> Self {
        Mem(vec![None; N].into_boxed_slice().try_into().unwrap())
    }

    pub fn read(&self, addr: u32) -> Result<u8, EmuError> {
        match (*self.0).get(addr as usize) {
            Some(&Some(v)) => Ok(v),
            Some(&None) => Err(EmuError::ReadUninitializedMemory { addr }),
            None => Err(EmuError::AddrOutOfBound { addr }),
        }
    }

    pub fn write(&mut self, addr: u32, value: u8) -> Result<(), EmuError> {
        match (*self.0).get_mut(addr as usize) {
            Some(v) => {
                *v = Some(value);
                Ok(())
            }
            None => Err(EmuError::AddrOutOfBound { addr }),
        }
    }

    pub fn load(&mut self, addr: u32, bytes: &[u8]) -> Result<(), EmuError> {
        if addr as usize >= N || addr as usize + bytes.len() > N {
            Err(EmuError::AddrOutOfBound { addr })
        } else {
            let bytes: Vec<Option<u8>> = bytes.iter().map(|&i| Some(i)).collect();
            (*self.0)[addr as usize..addr as usize + bytes.len()].copy_from_slice(bytes.as_slice());
            Ok(())
        }
    }
}
impl Default for Mem {
    fn default() -> Self {
        Self::new()
    }
}

