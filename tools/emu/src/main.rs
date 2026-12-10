mod machine;

use std::{
    fs::File,
    io::{BufWriter, Write},
    process::ExitCode,
};

use emu::{asm_parser, error::EmuError};
use isa::{Cause, DecodeError, Instruction as I};
use machine::{Control, Machine};

const COLOR_PALETTE: [[u8; 3]; 16] = [
    [0x0, 0x0, 0x0], // 0  黑
    [0x0, 0x0, 0xA], // 1  深藍
    [0x0, 0xA, 0x0], // 2  深綠
    [0x0, 0xA, 0xA], // 3  深青
    [0xA, 0x0, 0x0], // 4  深紅
    [0xA, 0x0, 0xA], // 5  深紫
    [0xA, 0x5, 0x0], // 6  棕
    [0xA, 0xA, 0xA], // 7  淺灰
    [0x5, 0x5, 0x5], // 8  深灰
    [0x5, 0x5, 0xF], // 9  藍
    [0x5, 0xF, 0x5], // 10 綠
    [0x5, 0xF, 0xF], // 11 青
    [0xF, 0x5, 0x5], // 12 紅
    [0xF, 0x5, 0xF], // 13 洋紅
    [0xF, 0xF, 0x5], // 14 黃
    [0xF, 0xF, 0xF], // 15 白
];

fn main_loop(machine: &mut Machine, program: Vec<u32>) -> Result<ExitCode, EmuError> {
    let mut display_frame_counter = 0;

    machine.mem.write_words(0, &program)?;

    loop {
        if !machine.pc.is_multiple_of(4) {
            return Err(EmuError::MisalignedRegisterValue {
                what: emu::error::Misaligned::Pc,
                value: machine.pc,
            });
        }
        let raw = machine.mem.read_u32(machine.pc)?;
        match I::decode(raw) {
            Ok(inst) => match machine.execute(inst)? {
                Control::Next => machine.pc += 4,
                Control::Jumped => {}
                Control::Halt => return Ok(ExitCode::SUCCESS),
                Control::DoubleFault => return Ok(ExitCode::FAILURE),
            },
            Err(DecodeError::Unimpl { .. }) => {
                let ctrl = machine.trap(Cause::Unimpl, false)?;
                match ctrl {
                    Control::Next => machine.pc += 4,
                    Control::Jumped => {}
                    Control::Halt => return Ok(ExitCode::SUCCESS),
                    Control::DoubleFault => return Ok(ExitCode::FAILURE),
                }
            }
            Err(DecodeError::ReservedSysreg { .. }) => {
                let ctrl = machine.trap(Cause::Invalid, false)?;
                match ctrl {
                    Control::Next => machine.pc += 4,
                    Control::Jumped => {}
                    Control::Halt => return Ok(ExitCode::SUCCESS),
                    Control::DoubleFault => return Ok(ExitCode::FAILURE),
                }
            }
            Err(err) => return Err(err.into()),
        }
        machine.vblank_counter += 1;
        if machine.vblank_counter >= 84000
            && let Some(frame) = machine.trigger_vblank()
        {
            let filename = format!("frame_{display_frame_counter:#04}.ppm");
            let mut out = BufWriter::new(File::create(filename).expect("unable to create file"));
            write!(out, "P6\n160 120\n255\n").unwrap();
            for y in 0..120 {
                for x in 0..160 {
                    let pixel = {
                        let i = y * 160 + x;
                        let word = frame[i / 8];
                        let shift = (8 - 1 - i % 8) * 4;
                        (word >> shift) & ((1 << 4) - 1)
                    };
                    let decoded = { COLOR_PALETTE[pixel as usize].map(|c| c * 17) };
                    out.write_all(&decoded).unwrap();
                }
            }

            out.flush().expect("unable to write file");
            display_frame_counter += 1;
        }
    }
}

fn main() -> ExitCode {
    let mut machine = Machine::new();
    let program = match asm_parser::parse() {
        Ok(v) => v,
        Err(err) => return err,
    };
    if program.len() * 4 > 0xFF00 {
        eprintln!("Program too big!");
        return ExitCode::from(64);
    }

    let emu_result = main_loop(&mut machine, program);
    if let Err(err) = emu_result {
        let pc = machine.pc;
        print!("error at {pc:#010x}: {err}");
        println!();
        let _ = machine.print_register();

        ExitCode::from(2)
    } else {
        emu_result.unwrap()
    }
}
