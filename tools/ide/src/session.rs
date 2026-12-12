//! One debugging session: a machine with a program loaded, breakpoints, and
//! what the views show. Instructions run only through `emu::run::step`, the
//! same pass the `emu` command runs in its main loop, so the IDE and the
//! command line always behave the same. This file only decides when to stop
//! (breakpoints, "step over", "step out") and reads the machine for the views.

use std::collections::{HashSet, VecDeque};

use emu::machine::Machine;
use emu::memory::mainmemory::MAIN_MEMORY_CELLS;
use emu::run::{Step, step, vblank_interrupt_ready};
use isa::Sysreg;

use crate::disasm::{self, LabelsAt};

/// SP after reset: the bottom of the operand stack.
pub const STACK_BASE: u32 = 0x0001_0000;
/// The end of main memory (96 KB).
pub const MAIN_MEMORY_END: u32 = (MAIN_MEMORY_CELLS * 4) as u32;
/// How many instructions the history keeps.
const HISTORY_LEN: usize = 256;

/// Where an address is, as docs/interfaces.md lays out the bus.
/// Only main memory can be read by the views: the emulator has no way yet to
/// look at the other regions without changing them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Main,
    Io,
    FrameBuffer,
    Sdram,
    Unmapped,
}

impl Region {
    pub fn of(addr: u32) -> Self {
        if (0xFF00..=0xFFFF).contains(&addr) {
            Region::Io
        } else if addr < MAIN_MEMORY_END {
            Region::Main
        } else if (0x0010_0000..=0x0010_257F).contains(&addr) {
            Region::FrameBuffer
        } else if (0x0400_0000..=0x07FF_FFFF).contains(&addr) {
            Region::Sdram
        } else {
            Region::Unmapped
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Region::Main => "main",
            Region::Io => "io",
            Region::FrameBuffer => "framebuffer",
            Region::Sdram => "sdram",
            Region::Unmapped => "unmapped",
        }
    }
}

/// Why the machine cannot run any more.
#[derive(Debug, Clone)]
pub enum Stopped {
    Halt { pc: u32 },
    DoubleFault { pc: u32 },
    Error { pc: u32, message: String },
}

/// Why `run` gave control back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// Ran `max` steps; the caller may go on.
    Budget,
    /// The next instruction has a breakpoint.
    Breakpoint,
    /// "Step over" or "step out" got back to where it was going.
    Reached,
    /// The machine stopped; see `Session::stopped`.
    Stopped,
}

/// Run until PC is `pc` with FP equal to `fp`: back in the same frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Until {
    pub pc: u32,
    pub fp: u32,
}

pub struct HistoryEntry {
    /// PC before the step.
    pub pc: u32,
    /// The word at PC, if it could be read.
    pub raw: Option<u32>,
    /// The step entered the vblank interrupt instead of running `raw`.
    pub interrupt: bool,
}

/// One frame of the call stack, read from the frame header at `fp`
/// (spec "Frame layout": saved FP, saved ENV, return PC, argc).
pub struct FrameInfo {
    pub fp: u32,
    pub saved_fp: Option<u32>,
    pub return_pc: Option<u32>,
    pub argc: Option<u32>,
}

pub struct Session {
    pub machine: Machine,
    pub program: Vec<u32>,
    pub labels: LabelsAt,
    pub breakpoints: HashSet<u32>,
    pub is_min: bool,
    /// Instructions run, as `--max-steps` counts them.
    pub steps: u64,
    /// vblank interrupts entered.
    pub interrupts: u64,
    /// Frames swapped to the display.
    pub frames: u32,
    /// The values `out` printed.
    pub out: Vec<u32>,
    pub history: VecDeque<HistoryEntry>,
    pub stopped: Option<Stopped>,
}

impl Session {
    /// A new machine with `program` at address 0, as the `emu` command loads it.
    pub fn new(program: Vec<u32>, labels: LabelsAt, is_min: bool) -> Result<Self, String> {
        if program.len() * 4 > 0xFF00 {
            return Err("Program too big!".to_string());
        }
        let mut machine = Machine::new();
        machine
            .mem
            .write_words(0, &program)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            machine,
            program,
            labels,
            breakpoints: HashSet::new(),
            is_min,
            steps: 0,
            interrupts: 0,
            frames: 0,
            out: Vec::new(),
            history: VecDeque::with_capacity(HISTORY_LEN),
            stopped: None,
        })
    }

    /// Runs up to `max` steps. Before every step but the first, stops at a
    /// breakpoint or when `until` is reached, so "continue" can leave the
    /// breakpoint it is on.
    pub fn run(&mut self, max: u64, until: Option<Until>) -> Pause {
        if self.stopped.is_some() {
            return Pause::Stopped;
        }
        for i in 0..max {
            let pc = self.machine.pc;
            if i > 0 {
                if self.breakpoints.contains(&pc) {
                    return Pause::Breakpoint;
                }
                if let Some(u) = until
                    && pc == u.pc
                    && self.reg(Sysreg::Fp) == Some(u.fp)
                {
                    return Pause::Reached;
                }
            }
            if let Some(stopped) = self.step_once() {
                self.stopped = Some(stopped);
                return Pause::Stopped;
            }
        }
        Pause::Budget
    }

    /// One pass of `emu::run::step`, keeping the history and the `out` values.
    fn step_once(&mut self) -> Option<Stopped> {
        let pc = self.machine.pc;
        let raw = self.peek(pc);
        let interrupt = vblank_interrupt_ready(&mut self.machine).unwrap_or(false);
        // `out` pops the top of stack and prints it; read it before the step.
        let out_value = if !interrupt && !self.is_min && raw.is_some_and(disasm::is_out) {
            self.top_of_stack()
        } else {
            None
        };

        let result = step(
            &mut self.machine,
            &mut None::<std::io::Sink>,
            &mut None,
            self.is_min,
            &mut self.frames,
            &mut |_, _| {},
        );

        if self.history.len() == HISTORY_LEN {
            self.history.pop_front();
        }
        self.history.push_back(HistoryEntry { pc, raw, interrupt });
        if !interrupt {
            self.steps += 1;
        }

        match result {
            Ok(Step::Continue) => {
                if interrupt {
                    self.interrupts += 1;
                }
                if let Some(v) = out_value {
                    self.out.push(v);
                }
                None
            }
            Ok(Step::Halt) => Some(Stopped::Halt {
                pc: self.machine.pc,
            }),
            Ok(Step::DoubleFault) => Some(Stopped::DoubleFault {
                pc: self.machine.pc,
            }),
            Ok(Step::Exit(_)) => Some(Stopped::Error {
                pc: self.machine.pc,
                message: "the emulator stopped".to_string(),
            }),
            Err(e) => Some(Stopped::Error {
                pc: self.machine.pc,
                message: e.to_string(),
            }),
        }
    }

    /// A system register, or `None` when it was never written.
    pub fn reg(&mut self, r: Sysreg) -> Option<u32> {
        self.machine.reg.read(r).ok()
    }

    /// The word at `addr` in main memory, without changing anything.
    /// `None` for an uninitialized word or another region.
    pub fn peek(&self, addr: u32) -> Option<u32> {
        if Region::of(addr) != Region::Main || !addr.is_multiple_of(4) {
            return None;
        }
        self.machine.mem.peek_u32(addr).ok()
    }

    pub fn top_of_stack(&mut self) -> Option<u32> {
        let sp = self.reg(Sysreg::Sp)?;
        self.peek(sp.checked_sub(4)?)
    }

    /// The label at or before `addr`, as `name` or `name+0x8`.
    pub fn symbolize(&self, addr: u32) -> Option<String> {
        let (base, names) = self
            .labels
            .iter()
            .filter(|(a, _)| **a <= addr)
            .max_by_key(|(a, _)| **a)?;
        let name = names.first()?;
        Some(if *base == addr {
            name.clone()
        } else {
            format!("{name}+{:#x}", addr - base)
        })
    }

    /// The call stack, newest frame first, following saved FP from FP.
    /// Stops at FP = 0 (no frame), at a header it cannot read, or after 64.
    pub fn frames(&mut self) -> Vec<FrameInfo> {
        let mut out = Vec::new();
        let mut fp = self.reg(Sysreg::Fp).unwrap_or(0);
        while fp != 0 && out.len() < 64 {
            let saved_fp = self.peek(fp);
            out.push(FrameInfo {
                fp,
                saved_fp,
                return_pc: self.peek(fp.wrapping_add(8)),
                argc: self.peek(fp.wrapping_add(12)),
            });
            match saved_fp {
                Some(next) if next != fp => fp = next,
                _ => break,
            }
        }
        out
    }

    /// The RGBA pixels (160 × 120) of one of the 8 frame buffers: the front
    /// (shown) or back (being drawn) buffer of `task`. Pixel order and
    /// palette are the ones `emu` saves frames with (docs/emulator.md 「畫面」).
    pub fn frame_rgba(&self, task: usize, back: bool, out: &mut [u8]) {
        let fb = &self.machine.mem.framebuffer;
        let (front_index, back_index) = fb.calculate_side_index(task & 3);
        let index = if back { back_index } else { front_index } as usize;
        let words = &fb.buffer[index * 2400..index * 2400 + 2400];
        for i in 0..160 * 120 {
            let word = words[i / 8];
            let shift = (8 - 1 - i % 8) * 4;
            let pixel = ((word >> shift) & 0xF) as usize;
            let [r, g, b] = emu::output::COLOR_PALETTE[pixel].map(|c| c * 17);
            out[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
}
