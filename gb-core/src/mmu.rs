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
    /// CGB: two 16 KiB VRAM banks ($FF4F bit 0 selects the one mapped at
    /// $8000–$9FFF); DMG: bank 0 only.
    vram: [[u8; 0x4000]; 2],
    vram_bank: u8,
    /// 32 KiB work RAM in 8 banks of 4 KiB (CGB): bank 0 at $C000–$CFFF,
    /// the $FF70-selected bank (0 → 1) at $D000–$DFFF; $E000–$FDFF mirrors
    /// $C000–$DFFF. DMG: 8 KiB, one bank.
    wram: [[u8; 0x1000]; 8],
    wram_bank: u8,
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
    /// CGB mode ($0143 bit 7): the colour registers below exist and the
    /// banks are live; in DMG mode they read their documented constants.
    cgb: bool,
    /// $FF4D SPD: bit 7 = current speed (read-only), bit 0 = switch armed.
    spd: u8,
    double_speed: bool,
    /// CGB palette RAM: 64 bytes per bank (32 colours, low byte first);
    /// bank 0 = BG/window ($FF68/$FF69), bank 1 = objects ($FF6A/$FF6B).
    cram: [[u8; 64]; 2],
    bgpi: u8,
    obpi: u8,
    /// VDMA ($FF51–$FF55): source/destination (low 4 bits ignored), blocks
    /// left, active + HDMA mode, and the post-cancel report.
    vdma_src: u16,
    vdma_dst: u16,
    vdma_left: u16,
    vdma_active: bool,
    vdma_hdma: bool,
    vdma_report: u8,
    /// Cycles left of the STOP pause (2050 M-cycles, DIV frozen).
    stop_pause: u32,
    /// Minimal APU state for the NR52 channel-status bits and the length
    /// counters (Pan Docs "Audio Registers"/"Audio details"): no synthesis.
    /// The length clock runs at 256 Hz = one tick per 16384 CPU cycles,
    /// doubled in double speed (the APU runs on real time like the PPU).
    /// A NRx1/NRx4 bit-7 trigger with the DAC on (NRx2 & $F8 != 0; CH3:
    /// NR32 volume != 0) sets the active bit; the length counter
    /// (64 - NRx1 bits 5-0, counting only while NRx4 bit 6 is set) then
    /// expires and clears it. NR52 bit 7 = power: writing 0 clears the
    /// active bits and stops triggers.
    apu_power: bool,
    ch_active: [bool; 4],
    ch_len: [u16; 4],
    len_en: [bool; 4],
    apu_cyc: u32,
    /// Debug-only (OGB_TRC): log CGB register writes. Never in state.
    pub trace: bool,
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
        Self::with_cgb(cart, cart.color())
    }

    /// As [`Mmu::new`], but with the console mode forced: `cgb` false gives
    /// the DMG register map (no CRAM/VRAM banks/SVBK/KEY1). The gameboy-doctor
    /// log comparison runs DMG test ROMs this way to match its DMG truth.
    pub fn with_cgb(cart: &crate::cartridge::Cartridge, cgb: bool) -> Mmu {
        let mut io = [0u8; 0x80];
        io[0x00] = 0xCF; // joypad: selects set, no buttons
        io[0x04] = 0xAB; // DIV
        io[0x0F] = 0xE1; // IF
        io[0x40] = 0x91; // LCDC
        io[0x41] = 0x85; // STAT
        io[0x47] = 0xFC; // BGP
        Mmu {
            rom: cart.bytes().to_vec(),
            vram: [[0; 0x4000]; 2],
            vram_bank: 0,
            wram: [[0; 0x1000]; 8],
            wram_bank: 0,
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
            cgb,
            spd: 0,
            double_speed: false,
            cram: [[0; 64]; 2],
            bgpi: 0,
            obpi: 0,
            vdma_src: 0,
            vdma_dst: 0,
            vdma_left: 0,
            vdma_active: false,
            vdma_hdma: false,
            vdma_report: 0xFF,
            stop_pause: 0,
            apu_power: true,
            ch_active: [false; 4],
            ch_len: [0; 4],
            len_en: [false; 4],
            apu_cyc: 0,
            trace: false,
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
        for bank in &self.vram {
            w.bytes(bank);
        }
        w.u8(self.vram_bank);
        for bank in &self.wram {
            w.bytes(bank);
        }
        w.u8(self.wram_bank);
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
        // CGB fields (M4): palette RAM, the palette indexes, speed and the
        // VDMA moment.
        for bank in &self.cram {
            w.bytes(bank);
        }
        w.u8(self.bgpi);
        w.u8(self.obpi);
        w.u8(self.spd);
        w.bool(self.double_speed);
        w.u16(self.vdma_src);
        w.u16(self.vdma_dst);
        w.u16(self.vdma_left);
        w.bool(self.vdma_active);
        w.bool(self.vdma_hdma);
        w.u8(self.vdma_report);
        w.u32(self.stop_pause);
    }

    /// Restore from a `state::Reader`. A state of another game (title
    /// mismatch) or a cartridge-RAM size this cartridge does not have is
    /// refused with one line; a cut-off file never panics (M3).
    pub fn read_state(&mut self, r: &mut crate::state::Reader) -> Result<(), String> {
        for bank in &mut self.vram {
            bank.copy_from_slice(r.bytes(0x4000)?);
        }
        self.vram_bank = r.u8()?;
        for bank in &mut self.wram {
            bank.copy_from_slice(r.bytes(0x1000)?);
        }
        self.wram_bank = r.u8()?;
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
        for bank in &mut self.cram {
            bank.copy_from_slice(r.bytes(64)?);
        }
        self.bgpi = r.u8()?;
        self.obpi = r.u8()?;
        self.spd = r.u8()?;
        self.double_speed = r.bool()?;
        self.vdma_src = r.u16()?;
        self.vdma_dst = r.u16()?;
        self.vdma_left = r.u16()?;
        self.vdma_active = r.bool()?;
        self.vdma_hdma = r.bool()?;
        self.vdma_report = r.u8()?;
        self.stop_pause = r.u32()?;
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
            vram_nonzero: self.vram.iter().flatten().filter(|&&b| b != 0).count(),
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
            0x8000..=0x9FFF => self.vram[self.vram_bank as usize][(addr - 0x8000) as usize],
            0xA000..=0xBFFF => self.read_ram(addr),
            0xC000..=0xFDFF => self.wram_read(addr),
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
                    self.io_read(addr)
                }
            }
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            // $FFFF: IE reads raw (pushpop_af ground truth: $B6 written
            // reads back $B6; no M4b test asserts IE upper bits).
            _ => self.ie,
        }
    }

    /// Work RAM read through the CGB bank map: $C000–$CFFF is bank 0,
    /// $D000–$DFFF the $FF70-selected bank (0 → 1), $E000–$FDFF mirrors
    /// $C000–$DFFF.
    fn wram_read(&self, addr: u16) -> u8 {
        let a = if addr >= 0xE000 {
            ((addr & 0x1FFF) | 0xC000) as usize
        } else {
            (addr - 0xC000) as usize
        };
        let bank = if a < 0x1000 {
            0
        } else {
            let b = self.wram_bank as usize;
            if b == 0 {
                1
            } else {
                b
            }
        };
        self.wram[bank][a & 0xFFF]
    }

    fn wram_write(&mut self, addr: u16, v: u8) {
        let a = if addr >= 0xE000 {
            ((addr & 0x1FFF) | 0xC000) as usize
        } else {
            (addr - 0xC000) as usize
        };
        let bank = if a < 0x1000 {
            0
        } else {
            let b = self.wram_bank as usize;
            if b == 0 {
                1
            } else {
                b
            }
        };
        self.wram[bank][a & 0xFFF] = v;
    }

    /// IO reads the plain `io[]` array does not carry: the CGB registers
    /// ($FF4D/$FF4F/$FF55/$FF68–$FF6B/$FF70) and their Non-CGB constants
    /// (Pan Docs "CGB Registers": each "always reads $FF" — $FF4F reads
    /// $FE — in compatibility mode).
    fn io_read(&self, addr: u16) -> u8 {
        if !self.cgb {
            return match addr {
                0xFF4D | 0xFF55 | 0xFF68..=0xFF6B | 0xFF70 => 0xFF,
                0xFF4F => 0xFE,
                _ => self.io[(addr - 0xFF00) as usize],
            };
        }
        match addr {
            0xFF4D => self.spd,
            0xFF26 => {
                // NR52: bit 7 power, bits 6-4 read 1, bits 3-0 = the
                // CH1-CH4 active bits (Pan Docs "Audio Registers").
                let mut v = 0x70 | (u8::from(self.apu_power) << 7);
                for (ch, active) in self.ch_active.iter().enumerate() {
                    if *active {
                        v |= 1 << ch;
                    }
                }
                v
            }
            0xFF4F => 0xFE | self.vram_bank, // bank in bit 0, all other bits 1
            0xFF55 => {
                if self.vdma_active {
                    ((self.vdma_left - 1) as u8) & 0x7F
                } else {
                    self.vdma_report
                }
            }
            0xFF68 => self.bgpi,
            0xFF69 => {
                if self.ppu_mode == 3 {
                    0xFF // CRAM inaccessible while the PPU reads it
                } else {
                    self.cram[0][usize::from(self.bgpi & 0x3F)]
                }
            }
            0xFF6A => self.obpi,
            0xFF6B => {
                if self.ppu_mode == 3 {
                    0xFF
                } else {
                    self.cram[1][usize::from(self.obpi & 0x3F)]
                }
            }
            0xFF70 => 0xF8 | self.wram_bank & 7,
            _ => self.io[(addr - 0xFF00) as usize],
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
        if self.trace && ((0xFF40..=0xFF6F).contains(&addr) || addr == 0xFFFF) {
            eprintln!(
                "io {:04X}={:02X} ly={:02X} mode={}",
                addr, v, self.io[0x44], self.ppu_mode
            );
        }
        match addr {
            0x0000..=0x7FFF => self.write_mapper(addr, v),
            0x8000..=0x9FFF => {
                if self.ppu_mode != 3 {
                    self.vram[self.vram_bank as usize][(addr - 0x8000) as usize] = v;
                    // blocked in mode 3
                }
            }
            0xA000..=0xBFFF => self.write_ram(addr, v),
            0xC000..=0xFDFF => self.wram_write(addr, v),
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
                    // Minimal APU (M4b): NR52 power + the CH1/CH2 length
                    // machinery interrupt_time's get_cpu_speed/sync_apu read.
                    // NRx1 bit 7 triggers (length reload from the same byte's
                    // bits 5-0), NRx4 bit 6 gates the length clock and bit 7
                    // re-triggers, NRx2/DAC off clears the active bit.
                    0x11 | 0x16 | 0x20 => {
                        self.io[o] = v;
                        if v & 0x80 != 0 {
                            let ch = (o - 0x11) / 5;
                            let dac = self.io[o + 1] & 0xF8 != 0;
                            self.apu_trigger(ch, v, dac);
                        }
                    }
                    0x14 | 0x19 | 0x23 => {
                        self.io[o] = v;
                        let ch = (o - 0x14) / 5;
                        self.len_en[ch] = v & 0x40 != 0;
                        if v & 0x80 != 0 {
                            let dac = self.io[o - 2] & 0xF8 != 0;
                            self.apu_trigger(ch, self.io[o - 3], dac);
                        }
                    }
                    0x12 | 0x17 | 0x21 => {
                        self.io[o] = v;
                        if v & 0xF8 == 0 {
                            self.ch_active[(o - 0x12) / 5] = false;
                        }
                    }
                    // CH3 (NR3x): length data in NR31, DAC in NR32's volume,
                    // trigger/length-enable in NR34.
                    0x1B => self.io[o] = v,
                    0x1C => {
                        self.io[o] = v;
                        if v & 0x70 == 0 {
                            self.ch_active[2] = false;
                        }
                    }
                    0x1E => {
                        self.io[o] = v;
                        self.len_en[2] = v & 0x40 != 0;
                        if v & 0x80 != 0 {
                            let dac = self.io[0x1C] & 0x70 != 0;
                            self.apu_trigger(2, self.io[0x1B], dac);
                        }
                    }
                    0x26 => {
                        self.io[o] = v;
                        self.apu_power = v & 0x80 != 0;
                        if !self.apu_power {
                            self.ch_active = [false; 4];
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
                    // CGB registers (M4); ignored in Non-CGB mode, where
                    // the addresses read their constants.
                    0x4D if self.cgb => self.spd = (self.spd & 0x80) | (v & 1),
                    0x4F if self.cgb => self.vram_bank = v & 1,
                    0x51 if self.cgb => {
                        self.vdma_src = (self.vdma_src & 0x00FF) | (u16::from(v) << 8)
                    }
                    0x52 if self.cgb => {
                        self.vdma_src = (self.vdma_src & 0xFF00) | u16::from(v & 0xF0)
                    }
                    0x53 if self.cgb => {
                        self.vdma_dst = (self.vdma_dst & 0x00FF) | (u16::from(v) << 8)
                    }
                    0x54 if self.cgb => {
                        self.vdma_dst = (self.vdma_dst & 0xFF00) | u16::from(v & 0xF0)
                    }
                    0x55 if self.cgb => self.vdma_start(v),
                    0x68 if self.cgb => self.bgpi = v,
                    0x69 if self.cgb => self.cram_write(0, v),
                    0x6A if self.cgb => self.obpi = v,
                    0x6B if self.cgb => self.cram_write(1, v),
                    0x70 if self.cgb => self.wram_bank = v & 7,
                    _ => self.io[o] = v,
                }
            }
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = v,
            _ => self.ie = v, // $FFFF
        }
    }

    /// One CRAM byte through $FF69/$FF6B: low byte first, the index
    /// moves on after each write when bit 7 of the index register is set,
    /// wrapping from 63 back to 0 (Pan Docs "Palettes"); reads never move
    /// it. CRAM is inaccessible (writes ignored) in mode 3.
    fn cram_write(&mut self, bank: usize, v: u8) {
        if self.ppu_mode == 3 {
            return;
        }
        let (idx, auto) = if bank == 0 {
            (self.bgpi, self.bgpi & 0x80 != 0)
        } else {
            (self.obpi, self.obpi & 0x80 != 0)
        };
        self.cram[bank][usize::from(idx & 0x3F)] = v;
        if auto {
            let next = (idx.wrapping_add(1)) & 0x3F | 0x80;
            if bank == 0 {
                self.bgpi = next;
            } else {
                self.obpi = next;
            }
        }
    }

    /// $FF55 write: start a transfer (bit 7 = HDMA mode) or cancel a
    /// running HDMA (Pan Docs "VDMA"). GDMA copies every block at once —
    /// the CPU is paused for it, which here is the write itself; HDMA
    /// copies one block per HBlank from `vdma_hblank`.
    fn vdma_start(&mut self, v: u8) {
        if v & 0x80 != 0 {
            self.vdma_active = true;
            self.vdma_hdma = true;
            self.vdma_left = u16::from(v & 0x7F) + 1;
            self.vdma_report = 0xFF;
        } else if self.vdma_active && self.vdma_hdma {
            // Cancel: report what remained, bit 7 set.
            self.vdma_report = 0x80 | (((self.vdma_left - 1) as u8) & 0x7F);
            self.vdma_active = false;
            self.vdma_hdma = false;
            self.vdma_left = 0;
        } else {
            self.vdma_copy(u16::from(v & 0x7F) + 1);
            self.vdma_report = 0xFF;
        }
    }

    /// Copy `blocks` 16-byte blocks now (GDMA, or one HDMA block): the
    /// source reads through the banked map (low 4 bits ignored), the
    /// destination writes the VRAM bank selected at copy time.
    fn vdma_copy(&mut self, blocks: u16) {
        let mut src = self.vdma_src & 0xFFF0;
        let mut dst = self.vdma_dst & 0x1FF0;
        for _ in 0..blocks {
            for i in 0..16u16 {
                let b = self.read_raw(src.wrapping_add(i));
                self.vram[self.vram_bank as usize][usize::from(dst.wrapping_add(i))] = b;
            }
            src = src.wrapping_add(16);
            dst = dst.wrapping_add(16);
        }
        self.vdma_src = src;
        self.vdma_dst = dst;
    }

    /// One HDMA block at the start of HBlank (PPU line boundary): the CPU
    /// is paused for the copy, which here is synchronous.
    pub fn vdma_hblank(&mut self) {
        if self.vdma_active && self.vdma_hdma {
            self.vdma_copy(1);
            self.vdma_left -= 1;
            if self.vdma_left == 0 {
                self.vdma_active = false;
                self.vdma_report = 0xFF;
            }
        }
    }

    /// STOP (Pan Docs "CGB Registers" $FF4D): with the switch armed the
    /// speed toggles and bit 0 clears; bit 7 then shows the new speed. The
    /// CPU stops for 2050 M-cycles afterwards and DIV does not tick.
    pub fn stop(&mut self) {
        if self.cgb && self.spd & 1 != 0 {
            self.double_speed = !self.double_speed;
            self.spd = u8::from(self.double_speed) << 7;
            self.stop_pause = 8200;
        }
    }

    pub fn cgb(&self) -> bool {
        self.cgb
    }

    pub fn double_speed(&self) -> bool {
        self.double_speed
    }

    /// Take and re-set the STOP pause remainder (gb.rs consumes it 4
    /// cycles at a time, PPU only — DIV frozen).
    pub fn take_stop_pause(&mut self) -> u32 {
        std::mem::take(&mut self.stop_pause)
    }

    pub fn set_stop_pause(&mut self, v: u32) {
        self.stop_pause = v;
    }

    /// Debug-only (OGB_DUMP): CRAM, tile maps, tile-slot occupancy, OAM and
    /// the CGB registers. Never called by the emulator itself.
    pub fn dump_cgb(&self) {
        for (bank, cram) in self.cram.iter().enumerate() {
            eprint!("cram{bank}:");
            for p in 0..8 {
                eprint!("  p{p}:");
                for c in 0..4 {
                    let o = (p * 4 + c) * 2;
                    let w = u16::from(cram[o]) | (u16::from(cram[o + 1]) << 8);
                    eprint!(" {w:04X}");
                }
            }
            eprintln!();
        }
        for (name, off) in [("map0", 0x1800usize), ("map1", 0x1C00)] {
            for (bank, vram) in self.vram.iter().enumerate() {
                eprint!("{name} b{bank}:");
                for r in 0..12 {
                    eprint!("\n  r{r:02X}:");
                    for &b in &vram[off + r * 32..off + r * 32 + 32] {
                        eprint!(" {:02X}", b);
                    }
                }
                eprintln!();
            }
        }
        for (bank, vram) in self.vram.iter().enumerate() {
            eprint!("tiles b{bank} nonzero slots:");
            for (t, slot) in vram.chunks(16).enumerate() {
                if slot.iter().any(|&b| b != 0) {
                    eprint!(" {t:02X}");
                }
            }
            eprintln!();
        }
        eprint!("oam:");
        for &b in &self.oam {
            eprint!(" {:02X}", b);
        }
        eprintln!();
        eprintln!(
            "lcdc={:02X} stat={:02X} scy={:02X} scx={:02X} wy={:02X} wly={:02X} bgp={:02X} obp0={:02X} obp1={:02X} vbk={}",
            self.io[0x40],
            self.io[0x41],
            self.io[0x42],
            self.io[0x43],
            self.io[0x4A],
            self.io[0x4B],
            self.io[0x47],
            self.io[0x48],
            self.io[0x49],
            self.vram_bank
        );
    }

    /// Raw VRAM bank byte for the PPU's tile/map fetches (PPU sees both
    /// banks at once; no mode gating — it renders in mode 0). `off` is
    /// within the bank ($0000–$3FFF).
    pub fn vram_byte(&self, bank: u8, off: u16) -> u8 {
        self.vram[bank as usize][off as usize]
    }

    /// One CRAM colour as 15-bit RGB (bank 0 = BG/window, 1 = objects).
    pub fn cram_color(&self, bank: usize, pal: u8, idx: u8) -> u16 {
        let o = (usize::from(pal & 7) * 4 + usize::from(idx & 3)) * 2;
        u16::from(self.cram[bank][o]) | (u16::from(self.cram[bank][o + 1]) << 8)
    }

    /// The timer's edge-detect signal: TAC enabled and the selected
    /// system-counter bit set.
    fn timer_signal(&self) -> bool {
        self.io[0x07] & 0x04 != 0 && self.sys & (1 << TIMER_BITS[(self.io[0x07] & 3) as usize]) != 0
    }

    /// A channel trigger (NRx1/NR34/NRx4 bit 7): reload the length counter
    /// (64 - bits 5-0) and set the NR52 active bit when the DAC is on and
    /// the APU is powered (Pan Docs "Audio Registers").
    fn apu_trigger(&mut self, ch: usize, len_data: u8, dac_on: bool) {
        self.ch_len[ch] = 64 - u16::from(len_data & 0x3F);
        self.ch_active[ch] = dac_on && self.apu_power;
    }

    /// One length clock (256 Hz = per 16384 CPU cycles, doubled in double
    /// speed): every length-enabled active channel decrements; reaching 0
    /// clears its NR52 active bit.
    fn apu_length_clock(&mut self) {
        for ch in 0..4 {
            if self.len_en[ch] && self.ch_active[ch] && self.ch_len[ch] > 0 {
                self.ch_len[ch] -= 1;
                if self.ch_len[ch] == 0 {
                    self.ch_active[ch] = false;
                }
            }
        }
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
            // The APU runs on real time: in double speed the CPU (and so
            // this counter) runs twice as fast, halving the length clock.
            self.apu_cyc += 1;
            let period = 16384u32 << u32::from(self.double_speed);
            if self.apu_cyc >= period {
                self.apu_cyc -= period;
                self.apu_length_clock();
            }
            if self.dma_active {
                self.dma_phase += 1;
                if self.dma_phase >= 4 {
                    self.dma_phase = 0;
                    // DMA source quirk (Mooneye oam_dma/sources-GS): the
                    // unit decodes $FE00-$FFFF as the WRAM mirror, i.e.
                    // $FE00 reads $DE00 and $FF00 reads $DF00, not OAM/IO.
                    let src = self.dma_src + u16::from(self.dma_idx);
                    let b = if src >= 0xFE00 {
                        self.wram_read(src)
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
