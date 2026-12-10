//! What the emulator writes out for judge and for people to check:
//! the stdout lines and the final state, the per-instruction trace, and the
//! frame images saved at vblank. The formats are in docs/emulator.md,
//! sections 「終端機的輸出和狀態碼」, 「和 CPU 比對」 and 「畫面」.
//!
//! The register lines of the final state are still printed by
//! `SysRegState::print` in the library crate.

use std::{
    fs::File,
    io::{BufWriter, Write},
};

use emu::error::EmuError;
use isa::Sysreg;

use crate::machine::Machine;

/// The line printed for each `out`.
pub(crate) fn print_out(value: u32) {
    println!("out {value:#010x}");
}

/// The first line of the final state when the program halts.
pub(crate) fn print_halt(pc: u32) {
    println!("halt at {:#010x}", pc);
}

/// The first line of the final state when `--max-steps` is reached.
/// `pc` is the next instruction, which was not run.
pub(crate) fn print_step_limit(pc: u32) {
    println!("step limit at {:#010x}", pc);
}

/// The first line of the final state on a double fault.
pub(crate) fn print_double_fault(pc: u32) {
    println!("double fault at {:#010x}", pc);
}

/// The first line of the final state when a strict check stops the emulator.
pub(crate) fn print_error(pc: u32, err: &EmuError) {
    print!("error at {pc:#010x}: {err}");
    println!();
}

/// The rest of the final state: the system registers and the stack.
pub(crate) fn print_final_state(machine: &mut Machine) -> Result<(), EmuError> {
    use Sysreg as S;
    for r in [
        S::Sp,
        S::Fp,
        S::Hp,
        S::Hl,
        S::Env,
        S::Tvec,
        S::Epc,
        S::Cause,
        S::Gb,
        S::Status,
    ] {
        machine.reg.print(r);
    }

    print!("stack ");
    let mut sp_bottom = 0x0001_0000;
    let sp_top = machine.reg.read(S::Sp).unwrap();
    if sp_bottom == sp_top {
        print!(" (empty)");
    } else {
        while sp_bottom + 4 <= sp_top {
            let value = machine.mem.read_u32(sp_bottom)?;
            print!(" {value:#010x}");
            sp_bottom += 4;
        }
    }
    println!();

    Ok(())
}

/// Writes one trace line for the instruction `raw` that ran at `pc`:
/// PC, machine word, SP and the top of stack after it.
pub(crate) fn write_trace_line(
    writer: &mut impl Write,
    machine: &mut Machine,
    pc: u32,
    raw: u32,
) -> std::io::Result<()> {
    let sp = machine.reg.read(Sysreg::Sp).unwrap();
    let tos = if sp == 0x00010000 {
        "--------".to_string()
    } else {
        match machine.mem.peek_u32(sp - 4) {
            Ok(v) => format!("{v:08x}").to_string(),
            Err(_) => String::from("--------"),
        }
    };

    let line = format!("{pc:08x} {raw:08x} {sp:08x} {tos}\n");
    writer.write_all(&line.into_bytes())
}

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

/// Saves `frame` (the 2,400 words of one frame buffer) as `frame_NNNN.ppm`
/// in the working directory, where NNNN is `number`.
pub fn save_frame(number: u32, frame: &[u32; 2400]) {
    let filename = format!("frame_{number:#04}.ppm");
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
}
