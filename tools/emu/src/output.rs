//! What the emulator writes out for judge and for people to check.
//!
//! For now this is the frame images saved at vblank. The format is in
//! docs/emulator.md, section 「畫面」.

use std::{
    fs::File,
    io::{BufWriter, Write},
};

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
