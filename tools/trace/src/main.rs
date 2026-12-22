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
use gb_core::ppu::Ppu;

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
        ppu.sync_mode(&mut mmu);
        let mut skip_log = false; // the reference never logs an ISR's first instruction
        // Per-step interleave, mirroring gb.rs: one CPU step (service /
        // halt tick / instruction), timer ticked by what it used, then
        // the PPU advanced by the same amount. The reference logs the
        // line for the about-to-execute PC, then checks interrupts — an
        // interrupted instruction still gets its line; no lines while halted.
        while left > 0 {
            let step_cycles: u32;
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
                        // Mirrors gb.rs service_interrupt: split push,
                        // IE re-checked after the high-byte push.
                        let old_sp = cpu.sp;
                        let pc = cpu.pc;
                        cpu.ime = false;
                        cpu.ei_delay = 0;
                        mmu.tick(8);
                        cpu.sp = cpu.sp.wrapping_sub(1);
                        mmu.write(cpu.sp, (pc >> 8) as u8);
                        let pending = mmu.io_get(0x0F) & mmu.ie_value() & 0x1F;
                        if pending == 0 {
                            cpu.pc = old_sp;
                        } else {
                            let bit = (0..5u8)
                                .find(|&i| pending & (1 << i) != 0)
                                .unwrap();
                            mmu.ack_interrupt(1 << bit);
                            cpu.sp = cpu.sp.wrapping_sub(1);
                            mmu.write(cpu.sp, pc as u8);
                            cpu.pc = 0x40 + bit as u16 * 8;
                        }
                        skip_log = true;
                        mmu.tick(12);
                        step_cycles = 20; // service consumes 20 cycles
                        ppu.step(&mut mmu, step_cycles);
                        mmu.io_set(0x44, 0x90); // log mode: LY reads $90
                        left = left.saturating_sub(step_cycles);
                        continue;
                    }
                    if was_halted {
                        // woke with IME off: re-loop so the next instruction
                        // is logged before it runs
                        mmu.tick(4); // the timer keeps ticking while halted
                        ppu.step(&mut mmu, 4);
                        mmu.io_set(0x44, 0x90);
                        left = left.saturating_sub(4);
                        continue;
                    }
                }
                if cpu.halted {
                    mmu.tick(4); // the timer keeps ticking while halted
                    ppu.step(&mut mmu, 4);
                    mmu.io_set(0x44, 0x90);
                    left = left.saturating_sub(4);
                    continue;
                }
                let t = cpu.exec_one(&mut mmu);
                mmu.tick(t); // DIV/TIMA advance exactly what this instruction used
                if cpu.ei_delay > 0 {
                    cpu.ei_delay -= 1;
                    if cpu.ei_delay == 0 {
                        cpu.ime = true;
                    }
                }
                ppu.step(&mut mmu, t);
                mmu.io_set(0x44, 0x90); // log mode: LY reads $90
                left = left.saturating_sub(t.max(1));
                executed += 1;
                if executed >= limit {
                    break 'frames;
                }
        }
    }
}