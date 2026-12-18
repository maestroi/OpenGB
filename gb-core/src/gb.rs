//! gb.rs — the console: wires cartridge, cpu, mmu and ppu. Steps consume
//! cycles (CPU executes, MMU ticks DIV, PPU advances LY), handles interrupts.

use crate::cartridge::Cartridge;
use crate::cpu::CpuState;
use crate::mmu::Mmu;
use crate::ppu::Ppu;

/// Cycles per frame: 456 cycles/line × 152 lines (+ vblank headroom the PPU
/// ignores here) = 70224, the DMG's 59.73 frames/s.
pub const CYCLES_PER_FRAME: u32 = 456 * 154;

pub struct Gb {
    cpu: CpuState,
    mmu: Mmu,
    ppu: Ppu,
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
        }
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
            let chunk = (crate::ppu::CYCLES_PER_LINE - self.ppu.line_cycles()).min(left);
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
    fn run_cpu(&mut self, mut left: u32) {
        while left > 0 {
            let req = self.mmu.io_get(0x0F) & self.mmu.ie_value() & 0x1F;
            if req != 0 {
                self.cpu.halted = false; // an interrupt request wakes HALT
                if self.cpu.ime {
                    self.service_interrupt(req);
                    self.mmu.tick(20); // service consumes 20 cycles
                    left = left.saturating_sub(20);
                    continue;
                }
            }
            if self.cpu.halted {
                self.mmu.tick(4); // the timer keeps ticking while halted
                left = left.saturating_sub(4);
                continue;
            }
            let t = self.cpu.exec_one(&mut self.mmu);
            self.mmu.tick(t); // DIV/TIMA advance exactly what this instruction used
            if self.cpu.ei_pending {
                self.cpu.ime = true;
                self.cpu.ei_pending = false;
            }
            left = left.saturating_sub(t.max(1));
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
