//! MMU: address map + DMG I/O registers (Pan Docs memory map). Pure: no I/O.
//!
//! M4 scope: ROM ONLY carts (roms/dmg-acid2.gb, roms/libbet.gb are 32KB).
//! MBC1 banking lands with the CPU test ROMs (M5); writes to $0000–$1FFF are
//! ignored until then. The joypad ($FF00) reads the BTN_* bits set through
//! [`Mmu::set_buttons`] (Pan Docs "Joypad Input": pressed = bit 0).

/// Cartridge RAM / open-bus read value when nothing is mapped there.
const OPEN_BUS: u8 = 0xFF;

/// JOYP button bits (Pan Docs "Joypad Input"): one bit per physical button;
/// the CLI's key map sets them, $FF00 reads a pressed button as 0.
pub const BTN_A: u8 = 1 << 0;
pub const BTN_B: u8 = 1 << 1;
pub const BTN_SELECT: u8 = 1 << 2;
pub const BTN_START: u8 = 1 << 3;
pub const BTN_RIGHT: u8 = 1 << 4;
pub const BTN_LEFT: u8 = 1 << 5;
pub const BTN_UP: u8 = 1 << 6;
pub const BTN_DOWN: u8 = 1 << 7;

/// Timer (Pan Docs "Timer and Divider Registers" / "Timer Obscure
/// Behaviour"): DIV is the high byte of a 16-bit system counter that
/// increments every CPU cycle. TIMA increments on the *falling* edge of
/// the bit of that counter selected by TAC ($FF07 low bits) while TAC bit
/// 2 is enabled — selects 00/01/10/11 watch bits 9/3/5/7 (periods
/// 1024/16/64/256 cycles). Resetting DIV or changing TAC can itself
/// create a falling edge. On overflow TIMA reads $00 for one M-cycle
/// (4 cycles), then TMA is copied and IF bit 2 is requested.
const TIMER_BITS: [u32; 4] = [9, 3, 5, 7];

pub struct Mmu {
    rom: Vec<u8>,
    vram: [u8; 0x2000],
    wram: [u8; 0x2000], // 8KB DMG WRAM; $C000–$FDFF mirrors $C000–$DFFF
    hram: [u8; 0x7F],
    io: [u8; 0x80],
    oam: [u8; 0xA0],
    ie: u8,
    sys: u16,         // system counter; DIV is its high byte
    timer_prev: bool, // last value of (TAC enable && selected sys bit)
    reload_in: u32,   // cycles until a pending overflow reload, 0 = none
    buttons: u8,
    serial_out: Vec<u8>,       // link-cable bytes sent since the last take
    serial: Option<(u32, u8)>, // Some((cycles_left, SB captured)); 0 = external: never counts down
    serial_queue: Vec<u8>,     // SB writes while active; chained on completion
    // Cartridge mapper. ROM ONLY ignores writes. MBC1 (Pan Docs "MBC1"):
    // 5-bit ROM bank ($2000–$3FFF, 0→1), 2-bit upper register, banking mode,
    // RAM gate. MBC3 (Pan Docs "MBC3"): 7-bit ROM bank (0→1), RAM bank
    // $00–$07 or RTC register $08–$0C, RAM/Timer gate, $00→$01 latch.
    // The RTC never ticks: writes land in `rtc`, reads see `rtc_latched`
    // (copied on the latch sequence) — registers hold what was written.
    // MBC5: 9-bit ROM bank, RAM bank, RAM gate.
    kind: crate::cartridge::CartKind,
    rom_bank: u16,
    rom_bank_hi: u8,
    ram_bank: u8,
    mode1: bool,
    ram_on: bool,
    rtc: [u8; 5],         // $08–$0C as written, never ticking
    rtc_latched: [u8; 5], // copy taken by the $00→$01 latch; reads see this
    latch_armed: bool,    // last $6000–$7FFF write was $00
    ram: Vec<u8>,
    log_mode: bool, // M7a: LY ($FF44) reads $90 (GOAL "Gameboy Doctor")
    ppu_mode: u8,   // current STAT mode, set by Ppu::sync_mode
    // OAM DMA (Pan Docs): one byte per M-cycle over 160 M-cycles; while
    // active the CPU can reach only HRAM and the $FF46 register itself.
    dma_active: bool,
    dma_src: u16,
    dma_idx: u8,
    dma_phase: u32,
}

/// M7b-2a headless diagnosis snapshot: the fields needed to classify a
/// stuck/blank run (CPU halted, LCD off, VRAM/OAM never populated, MBC1
/// bank switch) without a debugger. Pure report — no behaviour change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DebugState {
    pub pc: u16,
    pub halted: bool,
    pub ime: bool,
    pub lcdc: u8,
    pub ly: u8,
    pub stat: u8,
    pub vram_nonzero: usize,
    pub oam_nonzero: usize,
    pub rom_bank: u16,
    pub rom_bank_hi: u8,
    pub mode1: bool,
}

impl DebugState {
    /// One `key=value` per line, in PLAN M7b-2a order; hex for register
    /// and bank values, `true`/`false` for flags, decimal for counts.
    pub fn render(&self) -> String {
        format!(
            "pc={:04X}\nhalted={}\nime={}\nlcdc={:02X}\nly={:02X}\nstat={:02X}\n\
             vram_nonzero={}\noam_nonzero={}\nrom_bank={:04X}\nrom_bank_hi={:02X}\nmode1={}\n",
            self.pc,
            self.halted,
            self.ime,
            self.lcdc,
            self.ly,
            self.stat,
            self.vram_nonzero,
            self.oam_nonzero,
            self.rom_bank,
            self.rom_bank_hi,
            self.mode1
        )
    }
}

impl Mmu {
    /// Post-boot DMG state per GOAL.md "Facts": LCDC=$91, STAT=$85, BGP=$FC,
    /// DIV=$AB, IF=$E1, IE=$00; everything else zero.
    pub fn new(cart: &crate::cartridge::Cartridge) -> Mmu {
        let mut io = [0u8; 0x80];
        io[0x00] = 0xCF; // joypad: selects set, no buttons
        io[0x04] = 0xAB; // DIV
        io[0x0F] = 0xE1; // IF
        io[0x40] = 0x91; // LCDC
        io[0x41] = 0x85; // STAT
        io[0x47] = 0xFC; // BGP
        Mmu {
            rom: cart.bytes().to_vec(),
            vram: [0; 0x2000],
            wram: [0; 0x2000],
            hram: [0; 0x7F],
            io,
            oam: [0; 0xA0],
            ie: 0x00,
            sys: 0xAB00, // post-boot DIV = $AB
            timer_prev: false,
            reload_in: 0,
            buttons: 0,
            serial_out: Vec::new(),
            serial: None,
            serial_queue: Vec::new(),
            kind: cart.kind(),
            rom_bank: 1, // power-on state reads bank 1 at $4000–$7FFF
            rom_bank_hi: 0,
            ram_bank: 0,
            mode1: false,
            ram_on: false,
            rtc: [0; 5],
            rtc_latched: [0; 5],
            latch_armed: false,
            ram: vec![0xFF; cart.sizes().1 as usize],
            log_mode: false,
            ppu_mode: 0,
            dma_active: false,
            dma_src: 0,
            dma_idx: 0,
            dma_phase: 0,
        }
    }

    /// The raw cartridge-RAM backing store ($A000–$BFFF window, all
    /// RAM banks, header $0149 size) — the byte-for-byte image a
    /// `.sav` file holds (M5).
    pub fn cart_ram(&self) -> &[u8] {
        &self.ram
    }

    /// Replace the cartridge RAM with a saved image. Only an exact
    /// size match (header $0149) is accepted: a wrong-size image
    /// leaves the RAM untouched and returns false, so the caller can
    /// warn and start fresh instead of panicking (M5).
    pub fn set_cart_ram(&mut self, data: &[u8]) -> bool {
        if data.len() != self.ram.len() {
            return false;
        }
        self.ram.copy_from_slice(data);
        true
    }

    /// Save-state payload (goal 3): every machine field that decides what
    /// happens next — memories, IO, IE, timer counter state, serial, the
    /// mapper registers and cartridge RAM, DMA progress — plus the cartridge
    /// title (a state of another game is refused on read, M3). The ROM
    /// itself, `kind` and `log_mode` come from the cartridge/CLI, not here.
    pub fn write_state(&self, w: &mut crate::state::Writer) {
        w.bytes(&self.vram);
        w.bytes(&self.wram);
        w.bytes(&self.hram);
        w.bytes(&self.io);
        w.bytes(&self.oam);
        w.u8(self.ie);
        w.u16(self.sys);
        w.bool(self.timer_prev);
        w.u32(self.reload_in);
        w.u8(self.buttons);
        w.vec(&self.serial_out);
        match self.serial {
            None => w.u8(0),
            Some((cycles_left, sb)) => {
                w.u8(1);
                w.u32(cycles_left);
                w.u8(sb);
            }
        }
        w.vec(&self.serial_queue);
        w.bytes(&self.rom[0x134..0x143]); // cartridge title
        w.u16(self.rom_bank);
        w.u8(self.rom_bank_hi);
        w.u8(self.ram_bank);
        w.bool(self.mode1);
        w.bool(self.ram_on);
        w.bytes(&self.rtc);
        w.bytes(&self.rtc_latched);
        w.bool(self.latch_armed);
        w.vec(&self.ram);
        w.u8(self.ppu_mode);
        w.bool(self.dma_active);
        w.u16(self.dma_src);
        w.u8(self.dma_idx);
        w.u32(self.dma_phase);
    }

    /// Restore from a `state::Reader`. A state of another game (title
    /// mismatch) or a cartridge-RAM size this cartridge does not have is
    /// refused with one line; a cut-off file never panics (M3).
    pub fn read_state(&mut self, r: &mut crate::state::Reader) -> Result<(), String> {
        self.vram.copy_from_slice(r.bytes(0x2000)?);
        self.wram.copy_from_slice(r.bytes(0x2000)?);
        self.hram.copy_from_slice(r.bytes(0x7F)?);
        self.io.copy_from_slice(r.bytes(0x80)?);
        self.oam.copy_from_slice(r.bytes(0xA0)?);
        self.ie = r.u8()?;
        self.sys = r.u16()?;
        self.timer_prev = r.bool()?;
        self.reload_in = r.u32()?;
        self.buttons = r.u8()?;
        self.serial_out = r.vec()?;
        self.serial = match r.u8()? {
            0 => None,
            1 => Some((r.u32()?, r.u8()?)),
            n => return Err(format!("state: unknown serial flag {n}")),
        };
        self.serial_queue = r.vec()?;
        let title = r.bytes(0x0F)?;
        if title != &self.rom[0x134..0x143] {
            return Err("state is from another game".to_string());
        }
        self.rom_bank = r.u16()?;
        self.rom_bank_hi = r.u8()?;
        self.ram_bank = r.u8()?;
        self.mode1 = r.bool()?;
        self.ram_on = r.bool()?;
        self.rtc.copy_from_slice(r.bytes(5)?);
        self.rtc_latched.copy_from_slice(r.bytes(5)?);
        self.latch_armed = r.bool()?;
        let ram = r.vec()?;
        if ram.len() != self.ram.len() {
            return Err("state's cartridge RAM size does not match this cartridge".to_string());
        }
        self.ram = ram;
        self.ppu_mode = r.u8()?;
        self.dma_active = r.bool()?;
        self.dma_src = r.u16()?;
        self.dma_idx = r.u8()?;
        self.dma_phase = r.u32()?;
        Ok(())
    }

    /// M7a log mode (GOAL "Gameboy Doctor"): "Its logs assume LY ($FF44)
    /// always reads $90: in `--log` mode only, LY reads $90." The real LY
    /// keeps advancing in the PPU; only reads see $90. The reference
    /// emulator behind Gameboy Doctor also reads IF raw (upper bits 0),
    /// unlike hardware ($E0 mask, Mooneye if_ie_registers, verified on
    /// DMG), so log mode reads IF raw too; normal runs mask $E0.
    pub fn set_log_mode(&mut self) {
        self.log_mode = true;
    }

    /// M7b-2a: snapshot for `--dump-state`. CPU fields come from `cpu`;
    /// LCDC/LY/STAT go through the existing `io_get` accessor (the raw
    /// LY, not the $90 log-mode read `read(0xFF44)` would return), and
    /// VRAM/OAM occupancy counts non-zero bytes in the backing arrays.
    pub fn debug_state(&self, cpu: &crate::cpu::CpuState) -> DebugState {
        DebugState {
            pc: cpu.pc,
            halted: cpu.halted,
            ime: cpu.ime,
            lcdc: self.io_get(0x40),
            ly: self.io_get(0x44),
            stat: self.io_get(0x41),
            vram_nonzero: self.vram.iter().filter(|&&b| b != 0).count(),
            oam_nonzero: self.oam.iter().filter(|&&b| b != 0).count(),
            rom_bank: self.rom_bank,
            rom_bank_hi: self.rom_bank_hi,
            mode1: self.mode1,
        }
    }

    /// Banked ROM read. $0000–$3FFF is bank 0 except MBC1 mode 1, where the
    /// upper bank bits select that region too. $4000–$7FFF is the current ROM
    /// bank; bank 0 reads as bank 1. Out-of-range banks mirror the ROM.
    /// MBC1 RAM bank: the secondary register only supplies RAM-bank bits
    /// on carts with more than one 8 KiB RAM bank (Pan Docs "MBC1": in a
    /// smaller cartridge the upper bits are ignored); mode 0 locks bank 0.
    fn mbc1_ram_bank(&self) -> usize {
        if self.mode1 && self.ram.len() > 0x2000 {
            self.rom_bank_hi as usize
        } else {
            0
        }
    }

    fn read_rom(&self, addr: u16) -> u8 {
        let bank = if addr < 0x4000 {
            if self.kind == crate::cartridge::CartKind::Mbc1 && self.mode1 && self.rom_banks() > 32
            {
                (self.rom_bank_hi as usize) << 5
            } else {
                0
            }
        } else {
            self.mapped_rom_bank()
        };
        let off = bank * 0x4000 + (addr & 0x3FFF) as usize;
        if self.rom.is_empty() {
            0
        } else {
            self.rom[off % self.rom.len()]
        }
    }

    fn rom_banks(&self) -> usize {
        (self.rom.len() / 0x4000).max(1)
    }

    fn mapped_rom_bank(&self) -> usize {
        let banks = self.rom_banks();
        let raw = match self.kind {
            crate::cartridge::CartKind::RomOnly => 1,
            crate::cartridge::CartKind::Mbc1 => {
                let low = (self.rom_bank as u8) & 0x1F;
                let low = if low == 0 { 1 } else { low };
                if banks > 32 {
                    ((self.rom_bank_hi as usize) << 5) | low as usize
                } else {
                    // ROM <= 512 KiB: upper bits not wired to the ROM chip.
                    low as usize
                }
            }
            crate::cartridge::CartKind::Mbc3 => {
                let b = self.rom_bank as usize;
                if b == 0 {
                    1
                } else {
                    b
                }
            }
            crate::cartridge::CartKind::Mbc5 => self.rom_bank as usize,
        };
        raw % banks
    }

    /// Index into `rtc`/`rtc_latched` when $4000–$5FFF has selected an
    /// MBC3 clock register ($08–$0C); `None` for RAM-bank selections and
    /// for selections above $0C (Pan Docs "MBC3" lists only $00–$0C).
    fn mbc3_rtc_index(&self) -> Option<usize> {
        if self.kind == crate::cartridge::CartKind::Mbc3 && (0x08..=0x0C).contains(&self.ram_bank) {
            Some((self.ram_bank - 0x08) as usize)
        } else {
            None
        }
    }

    fn read_ram(&self, addr: u16) -> u8 {
        if !self.ram_on {
            return OPEN_BUS;
        }
        // MBC3 $08–$0C: the latched clock register (RAM/Timer enable
        // gates the RTC too, as for RAM). Never ticking.
        if let Some(i) = self.mbc3_rtc_index() {
            return self.rtc_latched[i];
        }
        if self.ram.is_empty() {
            return OPEN_BUS;
        }
        let bank = match self.kind {
            crate::cartridge::CartKind::Mbc1 => self.mbc1_ram_bank(),
            crate::cartridge::CartKind::Mbc3 => {
                if self.ram_bank > 0x07 {
                    return OPEN_BUS; // $0D–$FF: neither RAM bank nor RTC
                }
                self.ram_bank as usize
            }
            crate::cartridge::CartKind::Mbc5 => self.ram_bank as usize,
            _ => 0,
        };
        let off = bank * 0x2000 + (addr - 0xA000) as usize;
        self.ram.get(off).copied().unwrap_or(OPEN_BUS)
    }

    fn write_ram(&mut self, addr: u16, v: u8) {
        if !self.ram_on {
            return;
        }
        if let Some(i) = self.mbc3_rtc_index() {
            self.rtc[i] = v; // held, not ticking; visible only once latched
            return;
        }
        if self.ram.is_empty() {
            return;
        }
        let bank = match self.kind {
            crate::cartridge::CartKind::Mbc1 => self.mbc1_ram_bank(),
            crate::cartridge::CartKind::Mbc3 => {
                if self.ram_bank > 0x07 {
                    return; // $0D–$FF: neither RAM bank nor RTC
                }
                self.ram_bank as usize
            }
            crate::cartridge::CartKind::Mbc5 => self.ram_bank as usize,
            _ => 0,
        };
        let off = bank * 0x2000 + (addr - 0xA000) as usize;
        if let Some(slot) = self.ram.get_mut(off) {
            *slot = v;
        }
    }

    fn write_mapper(&mut self, addr: u16, v: u8) {
        match self.kind {
            crate::cartridge::CartKind::RomOnly => {}
            crate::cartridge::CartKind::Mbc1 => match addr {
                0x0000..=0x1FFF => self.ram_on = (v & 0x0F) == 0x0A,
                0x2000..=0x3FFF => self.rom_bank = u16::from(v & 0x1F),
                0x4000..=0x5FFF => self.rom_bank_hi = v & 3,
                _ => self.mode1 = v & 1 != 0,
            },
            crate::cartridge::CartKind::Mbc3 => match addr {
                0x0000..=0x1FFF => self.ram_on = (v & 0x0F) == 0x0A,
                0x2000..=0x3FFF => self.rom_bank = u16::from(v & 0x7F),
                0x4000..=0x5FFF => self.ram_bank = v,
                _ => {
                    // Latch: $00 then $01 copies the (never ticking)
                    // clock registers into the latched copy reads see.
                    if v == 0x00 {
                        self.latch_armed = true;
                    } else if v == 0x01 {
                        if self.latch_armed {
                            self.rtc_latched = self.rtc;
                        }
                        self.latch_armed = false;
                    }
                }
            },
            crate::cartridge::CartKind::Mbc5 => match addr {
                0x0000..=0x1FFF => self.ram_on = (v & 0x0F) == 0x0A,
                0x2000..=0x2FFF => {
                    self.rom_bank = (self.rom_bank & 0x100) | u16::from(v);
                }
                0x3000..=0x3FFF => {
                    self.rom_bank = (self.rom_bank & 0xFF) | (u16::from(v & 1) << 8);
                }
                0x4000..=0x5FFF => self.ram_bank = v & 0x0F,
                _ => {}
            },
        }
    }

    /// Start an OAM DMA (Pan Docs "OAM DMA"): 160 bytes from $xx00–$xx9F
    /// into OAM, one per M-cycle (4 cycles), advanced by tick_partial.
    /// Games copy the sprite table here every frame.
    fn oam_dma(&mut self, page: u8) {
        self.dma_src = u16::from(page) << 8;
        self.dma_idx = 0;
        self.dma_phase = 0;
        self.dma_active = true;
    }

    /// Current PPU mode (STAT bits 0–1), supplied by Ppu::sync_mode so
    /// OAM/VRAM accesses can be blocked in modes 2/3 (Pan Docs
    /// "Rendering").
    pub fn set_ppu_mode(&mut self, mode: u8) {
        self.ppu_mode = mode;
    }

    pub fn read(&self, addr: u16) -> u8 {
        if self.dma_active && !(0xFF80..=0xFFFE).contains(&addr) && addr != 0xFF46 {
            return OPEN_BUS; // CPU reaches only HRAM during DMA
        }
        if (0xFE00..=0xFE9F).contains(&addr) && (self.ppu_mode == 2 || self.ppu_mode == 3) {
            return OPEN_BUS; // OAM blocked in modes 2/3
        }
        if (0x8000..=0x9FFF).contains(&addr) && self.ppu_mode == 3 {
            return OPEN_BUS; // VRAM blocked in mode 3
        }
        self.read_raw(addr)
    }

    /// Unblocked read (DMA source, PPU rendering): no mode/DMA gating,
    /// but IF/IE still read their upper bits as 1.
    fn read_raw(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.read_rom(addr),
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize],
            0xA000..=0xBFFF => self.read_ram(addr),
            0xC000..=0xFDFF => self.wram[(addr & 0x1FFF) as usize],
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize],
            0xFEA0..=0xFEFF => OPEN_BUS,
            0xFF00..=0xFF7F => {
                if addr == 0xFF00 {
                    self.read_joypad()
                } else if addr == 0xFF44 && self.log_mode {
                    0x90 // log mode: LY reads $90 (M7a)
                } else if addr == 0xFF0F && !self.log_mode {
                    self.io[0x0F] | 0xE0 // IF upper bits read as 1
                } else {
                    self.io[(addr - 0xFF00) as usize]
                }
            }
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            // $FFFF: IE reads raw (pushpop_af ground truth: $B6 written
            // reads back $B6; no M4b test asserts IE upper bits).
            _ => self.ie,
        }
    }

    /// JOYP read (Pan Docs "Joypad Input"): bits 5/4 of $FF00 select which
    /// group reads into the lower nibble — bit 5 = 0 → buttons (bit3 Start,
    /// bit2 Select, bit1 B, bit0 A), bit 4 = 0 → d-pad (bit3 Down, bit2 Up,
    /// bit1 Left, bit0 Right); a pressed button reads as 0, so both groups
    /// selected ($30) read $F. The select bits stay readable in bits 5/4.
    fn read_joypad(&self) -> u8 {
        let sel = self.io[0];
        let mut nib = 0x0F;
        if (sel & 0x10) == 0 {
            let pressed = (((self.buttons & BTN_DOWN) != 0) as u8) << 3
                | (((self.buttons & BTN_UP) != 0) as u8) << 2
                | (((self.buttons & BTN_LEFT) != 0) as u8) << 1
                | ((self.buttons & BTN_RIGHT) != 0) as u8;
            nib &= !pressed;
        }
        if (sel & 0x20) == 0 {
            let pressed = (((self.buttons & BTN_START) != 0) as u8) << 3
                | (((self.buttons & BTN_SELECT) != 0) as u8) << 2
                | (((self.buttons & BTN_B) != 0) as u8) << 1
                | ((self.buttons & BTN_A) != 0) as u8;
            nib &= !pressed;
        }
        (sel & 0x30) | nib
    }

    /// Set the pressed buttons (BTN_* bits) for the next $FF00 reads.
    pub fn set_buttons(&mut self, pressed: u8) {
        self.buttons = pressed;
    }

    /// Link-cable bytes sent since the last call: each SB write followed by
    /// an $81 SC write produced one. Pure channel — the CLI prints them.
    pub fn take_serial(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.serial_out)
    }

    pub fn write(&mut self, addr: u16, v: u8) {
        if self.dma_active && !(0xFF80..=0xFFFE).contains(&addr) && addr != 0xFF46 {
            return; // CPU writes only HRAM during DMA
        }
        match addr {
            0x0000..=0x7FFF => self.write_mapper(addr, v),
            0x8000..=0x9FFF => {
                if self.ppu_mode != 3 {
                    self.vram[(addr - 0x8000) as usize] = v; // blocked in mode 3
                }
            }
            0xA000..=0xBFFF => self.write_ram(addr, v),
            0xC000..=0xFDFF => self.wram[(addr & 0x1FFF) as usize] = v,
            0xFE00..=0xFE9F => {
                if self.ppu_mode != 2 && self.ppu_mode != 3 {
                    self.oam[(addr - 0xFE00) as usize] = v; // blocked in modes 2/3
                }
            }
            0xFEA0..=0xFEFF => {}
            0xFF00..=0xFF7F => {
                let o = (addr - 0xFF00) as usize;
                match o {
                    0x04 => {
                        // Writing DIV resets the system counter to 0; if
                        // the selected bit was 1, that reset is a falling
                        // edge and TIMA increments (Pan Docs, obscure
                        // behaviour).
                        if self.timer_signal() {
                            self.inc_tima();
                        }
                        self.sys = 0;
                        self.io[0x04] = 0;
                        self.timer_prev = false;
                    }
                    0x05 if self.reload_in == 5 => {
                        // Writing TIMA in the overflow's own cycle
                        // cancels the overflow: no reload, no IF.
                        self.reload_in = 0;
                        self.io[o] = v;
                    }
                    0x07 => {
                        // Changing TAC can create a falling edge: a set
                        // bit selected before, unset (or timer disabled)
                        // after.
                        let was = self.timer_signal();
                        self.io[o] = v;
                        let now = self.timer_signal();
                        self.timer_prev = now;
                        if was && !now {
                            self.inc_tima();
                        }
                    }
                    0x46 => {
                        self.io[0x46] = v;
                        self.oam_dma(v);
                    }
                    0x01 => {
                        if self.serial.is_some() {
                            self.serial_queue.push(v);
                        }
                        self.io[o] = v;
                    }
                    0x02 => {
                        self.io[o] = v;
                        if v & 0x80 == 0 {
                            self.serial = None;
                            self.serial_queue.clear();
                        } else if self.serial.is_none() {
                            self.serial = Some((if v & 1 != 0 { 4096 } else { 0 }, self.io[0x01]));
                        }
                        // bit 7 set while active: a level, not an edge — no restart.
                    }
                    _ => self.io[o] = v,
                }
            }
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = v,
            _ => self.ie = v, // $FFFF
        }
    }

    /// The timer's edge-detect signal: TAC enabled and the selected
    /// system-counter bit set.
    fn timer_signal(&self) -> bool {
        self.io[0x07] & 0x04 != 0 && self.sys & (1 << TIMER_BITS[(self.io[0x07] & 3) as usize]) != 0
    }

    /// TIMA increments. On overflow TIMA becomes $00 and the TMA copy +
    /// IF request are deferred by `reload_in` cycles (4: TIMA reads
    /// $00 for one M-cycle, Pan Docs), per Pan Docs.
    fn inc_tima(&mut self) {
        if self.io[0x05] == 0xFF {
            self.io[0x05] = 0x00;
            self.reload_in = 5;
        } else {
            self.io[0x05] = self.io[0x05].wrapping_add(1);
        }
    }

    pub fn tick(&mut self, cycles: u32) {
        self.tick_partial(cycles);
    }

    /// Advance the system counter one cycle at a time: a pending overflow
    /// reload lands after its delay (using the then-current TMA, so a
    /// TMA write in the window is copied), and a falling edge of the
    /// selected bit increments TIMA. gb.rs ticks in two pieces so a
    /// timer read lands one cycle into the instruction.
    pub fn tick_partial(&mut self, cycles: u32) {
        for _ in 0..cycles {
            if let Some((mut left, byte)) = self.serial.take() {
                if left == 0 {
                    self.serial = Some((0, byte)); // external: stays in flight
                } else {
                    left -= 1;
                    if left == 0 {
                        self.serial_out.push(byte);
                        self.io[0x0F] |= 0x08;
                        if self.serial_queue.is_empty() {
                            self.io[0x02] &= !0x80;
                        } else {
                            let next = self.serial_queue.remove(0);
                            self.io[0x01] = next;
                            self.serial = Some((4096, next));
                        }
                    } else {
                        self.serial = Some((left, byte));
                    }
                }
            }
            if self.reload_in > 0 {
                self.reload_in -= 1;
                if self.reload_in == 1 {
                    // IF is requested one cycle before the TMA copy
                    // lands (rapid_toggle's BC assertion pins this
                    // phase; the copy itself follows on the next tick).
                    self.io[0x0F] |= 0x04;
                }
                if self.reload_in == 0 {
                    self.io[0x05] = self.io[0x06];
                }
            }
            self.sys = self.sys.wrapping_add(1);
            self.io[0x04] = (self.sys >> 8) as u8;
            let now = self.timer_signal();
            if self.timer_prev && !now {
                self.inc_tima();
            }
            self.timer_prev = now;
            if self.dma_active {
                self.dma_phase += 1;
                if self.dma_phase >= 4 {
                    self.dma_phase = 0;
                    // DMA source quirk (Mooneye oam_dma/sources-GS): the
                    // unit decodes $FE00-$FFFF as the WRAM mirror, i.e.
                    // $FE00 reads $DE00 and $FF00 reads $DF00, not OAM/IO.
                    let src = self.dma_src + u16::from(self.dma_idx);
                    let b = if src >= 0xFE00 {
                        self.wram[(src & 0x1FFF) as usize]
                    } else {
                        self.read_raw(src)
                    };
                    self.oam[self.dma_idx as usize] = b;
                    self.dma_idx += 1;
                    if self.dma_idx >= 0xA0 {
                        self.dma_active = false;
                    }
                }
            }
        }
    }

    /// PPU writes LY/STAT and friends here (no side effects on these).
    pub fn io_set(&mut self, off: u8, v: u8) {
        self.io[off as usize] = v;
    }

    pub fn io_get(&self, off: u8) -> u8 {
        self.io[off as usize]
    }

    pub fn ie_value(&self) -> u8 {
        self.ie
    }

    /// Acknowledge interrupt(s): clear the given IF bits.
    pub fn ack_interrupt(&mut self, mask: u8) {
        self.io[0x0F] &= !mask;
    }
}
