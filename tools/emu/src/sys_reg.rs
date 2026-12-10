use isa::Sysreg;

use crate::error::EmuError;

pub struct SysRegState {
    sp: u32,
    fp: u32,
    hp: Option<u32>,
    hl: Option<u32>,
    env: Option<u32>,
    tvec: u32,
    epc: Option<u32>,
    cause: Option<u32>,
    gb: Option<u32>,
    status: u32,
}

impl SysRegState {
    pub fn new() -> Self {
        Self {
            sp: 0x00010000,
            fp: 0,
            tvec: 0,
            status: 0,
            hp: None,
            hl: None,
            env: None,
            epc: None,
            cause: None,
            gb: None,
        }
    }

    pub fn read(&mut self, field: Sysreg) -> Result<u32, EmuError> {
        use Sysreg as S;
        let result = match field {
            S::Sp => self.sp,
            S::Fp => self.fp,
            S::Tvec => self.tvec,
            S::Status => self.status,

            S::Hp if self.hp.is_some() => self.hp.unwrap(),
            S::Hl if self.hl.is_some() => self.hl.unwrap(),
            S::Env if self.env.is_some() => self.env.unwrap(),
            S::Epc if self.epc.is_some() => self.epc.unwrap(),
            S::Cause if self.cause.is_some() => self.cause.unwrap(),
            S::Gb if self.gb.is_some() => self.gb.unwrap(),
            _ => return Err(EmuError::ReadUninitializedSysReg { reg: field }),
        };
        Ok(result)
    }

    pub fn write(&mut self, field: Sysreg, value: u32) {
        use Sysreg as S;
        match field {
            S::Sp => self.sp = value,
            S::Fp => self.fp = value,
            S::Tvec => self.tvec = value,
            S::Status => self.status = value,

            S::Hp => self.hp = Some(value),
            S::Hl => self.hl = Some(value),
            S::Env => self.env = Some(value),
            S::Epc => self.epc = Some(value),
            S::Cause => self.cause = Some(value),
            S::Gb => self.gb = Some(value),
        }
    }

    pub fn print(&self, field: Sysreg) {
        let print_value = |name: &str, value: Option<u32>| match value {
            Some(v) => println!("{name:<6} {v:#010x}"),
            None => println!("{name:<6} -"),
        };

        use Sysreg as S;
        match field {
            S::Sp => print_value("sp", Some(self.sp)),
            S::Fp => print_value("fp", Some(self.fp)),
            S::Hp => print_value("hp", self.hp),
            S::Hl => print_value("hl", self.hl),
            S::Env => print_value("env", self.env),
            S::Tvec => print_value("tvec", Some(self.tvec)),
            S::Epc => print_value("epc", self.epc),
            S::Cause => print_value("cause", self.cause),
            S::Gb => print_value("gb", self.gb),
            S::Status => print_value("status", Some(self.status)),
        }
    }
}

impl Default for SysRegState {
    fn default() -> Self {
        Self::new()
    }
}
