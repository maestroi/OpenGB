//! gb.rs — the console: wires cartridge, cpu, mmu and ppu. Steps consume
//! cycles (CPU executes, MMU ticks DIV, PPU advances LY), handles interrupts.

use crate::cartridge::Cartridge;
use crate::cpu::CpuState;
use crate::mmu::Mmu;
use crate::ppu::Ppu;

/// Cycles per frame: 456 cycles/line × 152 lines (+ vblank headroom the PPU
/// ignores here) = 70224, the DMG's 59.73 frames/s.
pub const CYCLES_PER_FRAME: u32 = 456 * 154;

/// Observes the console from the CLI (ARCHITECTURE.md): `before_exec` is
/// called for every executed instruction BEFORE it runs (PCMEM = the 4 bytes
/// at PC) and `serial_byte` for every link-cable byte sent. Implemented in
/// opengb; drives `--log` (M7a) and `--serial` (M5a).
pub trait Observer {
    fn before_exec(&mut self, s: &CpuState, pc_mem: [u8; 4]);
    fn serial_byte(&mut self, b: u8);
}

pub struct Gb {
    cpu: CpuState,
    mmu: Mmu,
    ppu: Ppu,
    observer: Option<Box<dyn Observer>>,
}

impl Gb {
    /// Post-boot DMG state per GOAL.md "Facts about the target" (Pan Docs,
    /// "Power Up Sequence"): registers as listed there, PC=$0100, IME off.
    pub fn new(cart: &Cartridge) -> Gb {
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
        Gb {
            cpu,
            mmu: Mmu::new(cart),
            ppu: Ppu::new(),
            observer: None,
        }
    }

    /// M7a: the CLI's observer (`--log` / `--serial`).
    pub fn set_observer(&mut self, o: Box<dyn Observer>) {
        self.observer = Some(o);
    }

    /// M7a log mode: LY ($FF44) reads $90 (GOAL "Gameboy Doctor").
    pub fn set_log_mode(&mut self) {
        self.mmu.set_log_mode();
    }

    /// Read access for tests and the CLI's status line.
    pub fn cpu(&self) -> &CpuState {
        &self.cpu
    }

    /// Memory access for tests (registers, VRAM, OAM).
    pub fn mmu(&self) -> &Mmu {
        &self.mmu
    }

    /// Mutable memory access for tests.
    pub fn mmu_mut(&mut self) -> &mut Mmu {
        &mut self.mmu
    }

    /// Link-cable bytes the game sent since the last call (M5 serial out).
    pub fn take_serial(&mut self) -> Vec<u8> {
        self.mmu.take_serial()
    }

    /// Consume `cycles`: hardware runs (PPU/LY), CPU executes, pending
    /// interrupts fire when IME is on. CPU and PPU advance together one
    /// scanline at a time, so writes between lines land on the next line.
    /// DIV/TIMA tick per executed instruction (inside `run_cpu`), never per
    /// chunk: Blargg's instr_timing calibrates against a timer overflow a
    /// ~32-cycle window after a TIMA write, so an increment may not land
    /// before the CPU cycles that caused it have run.
    pub fn step(&mut self, cycles: u32) {
        let mut left = cycles;
        while left > 0 {
            self.ppu.sync_mode(&mut self.mmu);
            let until_line = crate::ppu::CYCLES_PER_LINE - self.ppu.line_cycles();
            let until_mode = self.ppu.cycles_until_mode_change(&self.mmu);
            let chunk = until_line.min(until_mode).min(left).max(1);
            self.ppu.step(&mut self.mmu, chunk);
            self.run_cpu(chunk);
            left -= chunk;
        }
    }

    /// CPU for `cycles`: interrupt service (which also wakes a halted CPU),
    /// then execution. EI's delay (Pan Docs, "EI"): IME turns on only after
    /// the instruction that follows EI completes — so an interrupt pending
    /// right after EI waits one instruction (the EI+HALT quirk falls out:
    /// HALT completes, IME turns on, the pending interrupt wakes it).
    /// A halted CPU wakes on any IF&IE request even with IME off (the halt
    /// bug, Pan Docs "HALT"): it resumes without running the ISR.
    ///
    /// Logging order (M7a, Gameboy Doctor's reference logs — verified by
    /// tools/trace against 02/03): the line is logged BEFORE the interrupt
    /// check, so an interrupted instruction still gets its line; an ISR's
    /// first instruction is never logged; nothing is logged while halted.
    fn run_cpu(&mut self, mut left: u32) {
        let mut skip_log = false; // an ISR's first instruction is not logged
        while left > 0 {
            let was_halted = self.cpu.halted;
            if !was_halted && !skip_log {
                self.log_instruction();
            }
            skip_log = false;
            let req = self.mmu.io_get(0x0F) & self.mmu.ie_value() & 0x1F;
            if req != 0 {
                self.cpu.halted = false; // an interrupt request wakes HALT
                if self.cpu.ime {
                    self.service_interrupt(req);
                    skip_log = true;
                    self.mmu.tick(20); // service consumes 20 cycles
                    left = left.saturating_sub(20);
                    continue;
                }
                if was_halted {
                    // Woke with IME off: consume the wake tick and re-loop so
                    // the next instruction is logged before it runs (M7: the
                    // reference logs it — tools/trace parity; without this
                    // the post-HALT instruction executes unlogged and every
                    // later line shifts).
                    self.mmu.tick(4); // the timer keeps ticking while halted
                    left = left.saturating_sub(4);
                    continue;
                }
            }
            if self.cpu.halted {
                self.mmu.tick(4); // the timer keeps ticking while halted
                left = left.saturating_sub(4);
                continue;
            }
            let t = self.cpu.exec_one(&mut self.mmu);
            // DIV/TIMA advance exactly what this instruction used.
            // Timer-register reads land one cycle into the instruction
            // (see CpuState::pending_io_read).
            if let Some(addr) = self.cpu.take_pending_io_read() {
                self.mmu.tick_partial(1);
                self.cpu.complete_io_read(&mut self.mmu, addr);
                self.mmu.tick_partial(t.saturating_sub(1));
            } else {
                self.mmu.tick_partial(t);
            }
            self.send_serial();
            if self.cpu.ei_pending {
                self.cpu.ime = true;
                self.cpu.ei_pending = false;
            }
            left = left.saturating_sub(t.max(1));
        }
    }

    /// M7a: one Gameboy Doctor line for the about-to-execute instruction.
    fn log_instruction(&mut self) {
        if let Some(o) = self.observer.as_mut() {
            let pc = self.cpu.pc;
            let pc_mem = [
                self.mmu.read(pc),
                self.mmu.read(pc.wrapping_add(1)),
                self.mmu.read(pc.wrapping_add(2)),
                self.mmu.read(pc.wrapping_add(3)),
            ];
            o.before_exec(&self.cpu, pc_mem);
        }
    }

    /// Hand link-cable bytes to the observer as they are sent. Without an
    /// observer they stay in the MMU for `take_serial` (`--serial` alone).
    fn send_serial(&mut self) {
        if self.observer.is_some() {
            let bytes = self.mmu.take_serial();
            for b in bytes {
                if let Some(o) = self.observer.as_mut() {
                    o.serial_byte(b);
                }
            }
        }
    }

    /// Highest-priority pending interrupt wins: vblank, lcd, timer, serial,
    /// joypad → vectors $40/$48/$50/$58/$60. Pan Docs "Interrupt handling":
    /// "a regular call, exactly like what would be performed by a call
    /// <address>" — the PC is pushed (PC only; flags are NOT saved) and IF's
    /// bit is cleared, IME off.
    fn service_interrupt(&mut self, pending: u8) {
        let bit = (0..5u8)
            .find(|&i| pending & (1 << i) != 0)
            .expect("pending");
        self.mmu.ack_interrupt(1 << bit);
        self.cpu.halted = false;
        self.cpu.ime = false;
        self.cpu.push16(&mut self.mmu, self.cpu.pc);
        self.cpu.pc = 0x40 + bit as u16 * 8;
    }

    /// The 160×144 framebuffer, shade indices 0–3.
    pub fn frame_buffer(&self) -> &[u8] {
        self.ppu.frame()
    }
}
