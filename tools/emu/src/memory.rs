use crate::error::Error;

pub const N: usize = 96 * 1024 / size_of::<u8>();

pub struct Mem(Box<[u8; N]>);
impl Mem {
    pub fn new() -> Self {
        Mem(vec![114; N].into_boxed_slice().try_into().unwrap())
    }

    pub fn read(&self, addr: u32) -> Result<u8, Error> {
        match (*self.0).get(addr as usize) {
            Some(&v) => Ok(v),
            None => Err(Error::AddrOutOfBound { addr }),
        }
    }

    pub fn write(&mut self, addr: u32, value: u8) -> Result<(), Error> {
        match (*self.0).get_mut(addr as usize) {
            Some(v) => {
                *v = value;
                Ok(())
            }
            None => Err(Error::AddrOutOfBound { addr }),
        }
    }

    pub fn load(&mut self, addr: u32, bytes: &[u8]) -> Result<(), Error> {
        if addr as usize >= N || addr as usize + bytes.len() > N {
            Err(Error::AddrOutOfBound { addr })
        } else {
            (*self.0)[addr as usize..addr as usize + bytes.len()].copy_from_slice(bytes);
            Ok(())
        }
    }
}
impl Default for Mem {
    fn default() -> Self {
        Self::new()
    }
}

