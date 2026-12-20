//! tools/trace — debug tracer: runs a ROM through gb-core's modules and prints
//! one Gameboy Doctor line per executed instruction (before it runs), like
//! `--log` will in M7. Mirrors gb.rs's step/run_cpu loop exactly (chunks by
//! scanline, EI delay, interrupt service) with LY forced to $90 (log mode,
//! GOAL.md "Gameboy Doctor" facts). Usage: `trace ROM [max_instrs] [frames]`
//! → trace on stdout. Compare with a reference: `openloop firstdiff OURS REF`.

use std::io::Write;

use gb_core::cartridge::Cartridge;
use gb_core::cpu::CpuState;
use gb_core::mmu::Mmu;
use gb_core::ppu::{Ppu, CYCLES_PER_LINE};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rom = args.first().cloned().expect("usage: trace ROM [max_instrs] [frames]");
    let limit: u64 = args
        .get(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(u64::MAX);
    let frames: u64 = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(u64::MAX);
    let bytes = std::fs::read(&rom).expect("read rom");
    let cart = Cartridge::load(&bytes).expect("load cart");
    let mut cpu = CpuState::new();
    cpu.a = 0x01;
    cpu.f = 0xB0;
    cpu.b = 0x00;
    cpu.c = 0x13;
    cpu.d = 0x00;
    cpu.e = 0xD8;
    cpu.h = 0x01;
    cpu.l = 0x4D;
    cpu.sp = 0xFFFE;
    cpu.pc = 0x0100;
    let mut mmu = Mmu::new(&cart);
    let mut ppu = Ppu::new();
    let out = std::io::stdout();
    let mut out = out.lock();
    let mut executed: u64 = 0;
    'frames: for _ in 0..frames {
        let mut left: u32 = gb_core::gb::CYCLES_PER_FRAME;
        while left > 0 {
            let chunk = (CYCLES_PER_LINE - ppu.line_cycles()).min(left);
            ppu.step(&mut mmu, chunk);
            mmu.io_set(0x44, 0x90); // log mode: LY reads $90
            // DIV/TIMA tick per instruction inside the run_cpu mirror below
            // (mirrors gb.rs: an increment may not precede the CPU cycles
            // that caused it).
            // run_cpu, traced (mirrors gb.rs; the reference logs the line for
            // the about-to-execute PC, then checks interrupts — an interrupted
            // instruction still gets its line; no lines while halted)
            let mut l = chunk;
            let mut skip_log = false; // the reference never logs an ISR's first instruction
            while l > 0 {
                let was_halted = cpu.halted;
                // The reference logs the about-to-execute PC first, then
                // checks interrupts (an interrupted instruction still gets
                // its line); nothing is logged while halted.
                if !was_halted && !skip_log {
                    let pc = cpu.pc;
                    writeln!(
                        out,
                        "A:{:02X} F:{:02X} B:{:02X} C:{:02X} D:{:02X} E:{:02X} H:{:02X} L:{:02X} SP:{:04X} PC:{:04X} PCMEM:{:02X},{:02X},{:02X},{:02X}",
                        cpu.a, cpu.f, cpu.b, cpu.c, cpu.d, cpu.e, cpu.h, cpu.l, cpu.sp, pc,
                        mmu.read(pc),
                        mmu.read(pc.wrapping_add(1)),
                        mmu.read(pc.wrapping_add(2)),
                        mmu.read(pc.wrapping_add(3)),
                    )
                    .expect("stdout");
                }
                skip_log = false;
                let req = mmu.io_get(0x0F) & mmu.ie_value() & 0x1F;
                if req != 0 {
                    cpu.halted = false; // halt bug: IF&IE wakes even with IME off
                    if cpu.ime {
                        let bit = (0..5u8).find(|&i| req & (1 << i) != 0).unwrap();
                        mmu.ack_interrupt(1 << bit);
                        cpu.ime = false;
                        cpu.push16(&mut mmu, cpu.pc);
                        cpu.pc = 0x40 + bit as u16 * 8;
                        skip_log = true;
                        mmu.tick(20); // service consumes 20 cycles
                        l = l.saturating_sub(20);
                        continue;
                    }
                    if was_halted {
                        // woke with IME off: re-loop so the next instruction
                        // is logged before it runs
                        mmu.tick(4); // the timer keeps ticking while halted
                        l = l.saturating_sub(4);
                        continue;
                    }
                }
                if cpu.halted {
                    mmu.tick(4); // the timer keeps ticking while halted
                    l = l.saturating_sub(4);
                    continue;
                }
                let t = cpu.exec_one(&mut mmu);
                mmu.tick(t); // DIV/TIMA advance exactly what this instruction used
                if cpu.ei_pending {
                    cpu.ime = true;
                    cpu.ei_pending = false;
                }
                l = l.saturating_sub(t.max(1));
                executed += 1;
                if executed >= limit {
                    break 'frames;
                }
            }
            left -= chunk;
        }
    }
}