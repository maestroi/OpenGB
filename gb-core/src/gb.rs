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
    skip_log: bool, // an ISR's first instruction is not logged
}

impl Gb {
    /// Post-boot DMG state per GOAL.md "Facts about the target" (Pan Docs,
    /// "Power Up Sequence"): registers as listed there, PC=$0100, IME off.
    pub fn new(cart: &Cartridge) -> Gb {
        Self::build(cart, cart.color())
    }

    /// Always boot in DMG mode, ignoring the cartridge's CGB flag. The
    /// gameboy-doctor log comparison runs DMG test ROMs this way: its truth
    /// log (and INITIAL_STATE) is the DMG post-boot register set.
    pub fn new_dmg(cart: &Cartridge) -> Gb {
        Self::build(cart, false)
    }

    fn build(cart: &Cartridge, cgb: bool) -> Gb {
        let mut cpu = CpuState::new();
        if cgb {
            // CGB start values (GOAL.md "Facts about the target", Pan Docs
            // "Power-Up Sequence" CGB column): A=$11 tells the game it runs
            // on a colour console; F has only Z set.
            cpu.a = 0x11;
            cpu.f = 0x80;
            cpu.b = 0x00;
            cpu.c = 0x00;
            cpu.d = 0xFF;
            cpu.e = 0x56;
            cpu.h = 0x00;
            cpu.l = 0x0D;
        } else {
            cpu.a = 0x01;
            cpu.f = 0xB0;
            cpu.b = 0x00;
            cpu.c = 0x13;
            cpu.d = 0x00;
            cpu.e = 0xD8;
            cpu.h = 0x01;
            cpu.l = 0x4D;
        }
        cpu.sp = 0xFFFE;
        cpu.pc = 0x0100;
        let mut ppu = Ppu::new();
        ppu.set_cgb(cgb);
        Gb {
            cpu,
            mmu: {
                let mut m = Mmu::with_cgb(cart, cgb);
                m.trace = std::env::var("OGB_TRC").is_ok();
                m
            },
            ppu,
            observer: None,
            skip_log: false,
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

    /// Load a saved cartridge-RAM image (M5): true on an exact
    /// header-$0149 size match, false (RAM untouched) otherwise.
    pub fn load_cart_ram(&mut self, data: &[u8]) -> bool {
        self.mmu.set_cart_ram(data)
    }

    /// The raw cartridge-RAM image to write to a `.sav` file (M5).
    pub fn cart_ram(&self) -> &[u8] {
        self.mmu.cart_ram()
    }

    /// Link-cable bytes the game sent since the last call (M5 serial out).
    pub fn take_serial(&mut self) -> Vec<u8> {
        self.mmu.take_serial()
    }

    /// Consume `cycles`, one CPU step at a time: interrupt service, a halt
    /// tick, or one instruction, with the timer ticked by exactly what the
    /// step used and the PPU advanced by the same amount after it. The
    /// per-step interleave keeps CPU and PPU phase-locked (chunking the
    /// PPU ahead and then executing whole instructions let the CPU drift
    /// ahead by up to an instruction per chunk — Mooneye di_timing-GS is
    /// calibrated to a 4-cycle window at VBlank). DIV/TIMA tick per
    /// executed instruction, never ahead of the CPU cycles that caused
    /// them: Blargg's instr_timing calibrates against a timer overflow a
    /// ~32-cycle window after a TIMA write. A line is rendered by
    /// Ppu::step when its boundary is crossed, after that line's CPU
    /// phase has run.
    pub fn step(&mut self, cycles: u32) {
        self.ppu.sync_mode(&mut self.mmu);
        let mut left = cycles;
        while left > 0 {
            let t = self.run_one();
            left = left.saturating_sub(t.max(1));
        }
    }

    /// One CPU step: interrupt service (which also wakes a halted CPU),
    /// a halt tick, or one instruction; returns the cycles consumed.
    /// EI's delay (Pan Docs, "EI"): IME turns on only after the
    /// instruction that follows EI completes — so an interrupt pending
    /// right after EI waits one instruction (the EI+HALT quirk falls out:
    /// HALT completes, IME turns on, the pending interrupt wakes it).
    /// A halted CPU wakes on any IF&IE request even with IME off (the halt
    /// bug, Pan Docs "HALT"): it resumes without running the ISR.
    ///
    /// Logging order (M7a, Gameboy Doctor's reference logs — verified by
    /// tools/trace against 02/03): the line is logged BEFORE the interrupt
    /// check, so an interrupted instruction still gets its line; an ISR's
    /// first instruction is never logged; nothing is logged while halted.
    fn run_one(&mut self) -> u32 {
        // The STOP pause (CGB, 2050 M-cycles): the CPU executes nothing,
        // DIV does not tick — only the PPU advances (Pan Docs $FF4D).
        let pause = self.mmu.take_stop_pause();
        if pause > 0 {
            let t = pause.min(4);
            self.mmu.set_stop_pause(pause - t);
            self.ppu.step(&mut self.mmu, t);
            return t;
        }
        let was_halted = self.cpu.halted;
        if !was_halted && !self.skip_log {
            self.log_instruction();
        }
        self.skip_log = false;
        let req = self.mmu.io_get(0x0F) & self.mmu.ie_value() & 0x1F;
        if req != 0 {
            self.cpu.halted = false; // an interrupt request wakes HALT
            if self.cpu.ime {
                self.service_interrupt(req);
                self.skip_log = true;
                self.ppu.step(&mut self.mmu, 20); // service consumes 20 cycles
                return 20;
            }
            if was_halted {
                // Woke with IME off: consume the wake tick and re-loop so
                // the next instruction is logged before it runs (M7: the
                // reference logs it — tools/trace parity; without this
                // the post-HALT instruction executes unlogged and every
                // later line shifts).
                self.mmu.tick(4);
                self.ppu.step(&mut self.mmu, 4);
                return 4;
            }
        }
        if self.cpu.halted {
            self.mmu.tick(4); // the timer keeps ticking while halted
            self.ppu.step(&mut self.mmu, 4);
            return 4;
        }
        let t = self.cpu.exec_one(&mut self.mmu);
        // DIV/TIMA advance exactly what this instruction used.
        // A deferred timer-register access lands on its M-cycle
        // (last, or next-to-last for a read-modify-write's read):
        // tick to it, complete it, then tick the remainder.
        let mut elapsed: u32 = 0;
        while let Some(p) = self.cpu.take_pending() {
            let at = p.at.min(t);
            if at > elapsed {
                self.mmu.tick_partial(at - elapsed);
                elapsed = at;
            }
            if let Some(next) = self.cpu.complete_pending(&mut self.mmu, p) {
                self.cpu.queue_pending(next);
            }
        }
        if elapsed < t {
            self.mmu.tick_partial(t - elapsed);
        }
        self.send_serial();
        // EI delay: IME turns on only after the instruction that
        // follows EI completes (countdown 2 set by EI, one tick per
        // executed instruction here).
        if self.cpu.ei_delay > 0 {
            self.cpu.ei_delay -= 1;
            if self.cpu.ei_delay == 0 {
                self.cpu.ime = true;
            }
        }
        self.ppu.step(&mut self.mmu, t);
        t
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
    /// bit is cleared, IME off. Dispatch is not atomic (Mooneye
    /// interrupts/ie_push): after the 2 wait M-cycles the PC's high byte is
    /// pushed, then IE/IF are re-evaluated — if the high-byte write landed
    /// on $FFFF (IE) and cancelled every request, dispatch aborts with PC
    /// set to the old SP and no IF bit cleared; otherwise the (possibly
    /// re-prioritised) highest request is dispatched and the low byte
    /// follows. Total 5 M-cycles = 20 cycles.
    fn service_interrupt(&mut self, _pending: u8) {
        self.cpu.halted = false;
        self.cpu.ime = false;
        self.cpu.ei_delay = 0;
        let old_sp = self.cpu.sp;
        let pc = self.cpu.pc;
        self.mmu.tick(8); // 2 wait M-cycles
        self.cpu.sp = self.cpu.sp.wrapping_sub(1);
        self.mmu.write(self.cpu.sp, (pc >> 8) as u8);
        let pending = self.mmu.io_get(0x0F) & self.mmu.ie_value() & 0x1F;
        if pending == 0 {
            // Cancelled by the high-byte push: PC := old SP, no low push,
            // no IF acknowledge (the $0000 `jp hl` trick in ie_push).
            self.cpu.pc = old_sp;
            self.mmu.tick(12);
            return;
        }
        let bit = (0..5u8)
            .find(|&i| pending & (1 << i) != 0)
            .expect("pending");
        self.mmu.ack_interrupt(1 << bit);
        self.cpu.sp = self.cpu.sp.wrapping_sub(1);
        self.mmu.write(self.cpu.sp, pc as u8);
        self.cpu.pc = 0x40 + bit as u16 * 8;
        self.mmu.tick(12);
    }

    /// M7b-2a: diagnosis snapshot for `--dump-state`, combining the CPU
    /// state with `Mmu::debug_state`.
    pub fn debug_state(&self) -> crate::mmu::DebugState {
        self.mmu.debug_state(&self.cpu)
    }

    /// The 160×144 framebuffer, shade indices 0–3.
    pub fn frame_buffer(&self) -> &[u8] {
        self.ppu.frame()
    }

    /// The CGB picture, 15-bit RGB per pixel; `None` in DMG mode.
    pub fn color_frame(&self) -> Option<&[u16]> {
        self.ppu.color_frame()
    }

    /// Save-state payload (goal 3): the whole machine moment — CPU, MMU,
    /// PPU and the logging skip flag — as bytes for `--save-state FILE`.
    /// Pure encoding; the file format (magic, version, atomic write) lives
    /// in `opengb`.
    pub fn save_state(&self) -> Vec<u8> {
        let mut w = crate::state::Writer(Vec::new());
        self.cpu.write_state(&mut w);
        self.mmu.write_state(&mut w);
        self.ppu.write_state(&mut w);
        w.u8(u8::from(self.skip_log));
        w.0
    }

    /// Restore the machine from a `--save-state` payload. Any mismatch
    /// (another game, cut-off payload, unknown tag) is one `Err` line,
    /// never a panic and never a half-loaded game (M3): the pre-load
    /// moment is kept as this module's own encoding and re-applied on
    /// failure, so a refused load leaves the machine exactly as it was.
    pub fn load_state(&mut self, bytes: &[u8]) -> Result<(), String> {
        let backup = self.save_state();
        match self.apply_state(bytes) {
            Ok(()) => Ok(()),
            Err(e) => {
                // The backup came from `save_state` on this same machine,
                // so re-applying it cannot fail; a refused load restores.
                let _ = self.apply_state(&backup);
                Err(e)
            }
        }
    }

    /// The raw payload decode — may leave this `Gb` inconsistent on error;
    /// only `load_state` calls it, around the backup/restore.
    fn apply_state(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut r = crate::state::Reader::new(bytes);
        self.cpu.read_state(&mut r)?;
        self.mmu.read_state(&mut r)?;
        self.ppu.read_state(&mut r)?;
        self.skip_log = r.u8()? != 0;
        if !r.done() {
            return Err("state file has trailing bytes".to_string());
        }
        Ok(())
    }
}
