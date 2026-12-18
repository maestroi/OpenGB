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

/// DIV runs at 1/16384 Hz: one tick per 256 CPU cycles.
/// Timer (Pan Docs "Timers"): TAC ($FF07) bit 2 enables; the low bits pick
/// the TIMA increment rate — 4096/262144/65536/16384 Hz = one increment per
/// 1024/16/64/256 CPU cycles. On overflow TIMA reloads TMA and IF bit 2 is
/// requested.
const TIMER_PERIODS: [u32; 4] = [1024, 16, 64, 256];

pub struct Mmu {
    rom: Vec<u8>,
    vram: [u8; 0x2000],
    wram: [u8; 0x2000], // 8KB DMG WRAM; $C000–$FDFF mirrors $C000–$DFFF
    hram: [u8; 0x7F],
    io: [u8; 0x80],
    oam: [u8; 0xA0],
    ie: u8,
    div_acc: u32,
    tima_acc: u32,
    buttons: u8,
    serial_out: Vec<u8>, // link-cable bytes sent since the last take
    // MBC1 (Pan Docs "MBC1"): 5-bit ROM bank register ($0000–$3FFF, 0→1),
    // 2-bit upper register ($4000–$5FFF, only for >512KiB ROMs), banking
    // mode ($6000–$7FFF), RAM gate (writes with $0A low nibble). The test
    // ROMs are ≤64KiB no-RAM MBC1, so the low region stays bank 0 and the
    // mode/hi registers have no observable effect.
    mbc1: bool,
    rom_bank: u8,
    rom_bank_hi: u8,
    mode1: bool,
    ram_on: bool,
    log_mode: bool, // M7a: LY ($FF44) reads $90 (GOAL "Gameboy Doctor")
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
            div_acc: 0,
            tima_acc: 0,
            buttons: 0,
            serial_out: Vec::new(),
            mbc1: cart.kind() == crate::cartridge::CartKind::Mbc1,
            rom_bank: 1, // power-on state reads bank 1 at $4000–$7FFF
            rom_bank_hi: 0,
            mode1: false,
            ram_on: false,
            log_mode: false,
        }
    }

    /// M7a log mode (GOAL "Gameboy Doctor"): "Its logs assume LY ($FF44)
    /// always reads $90: in `--log` mode only, LY reads $90." The real LY
    /// keeps advancing in the PPU; only reads see $90.
    pub fn set_log_mode(&mut self) {
        self.log_mode = true;
    }

    /// MBC1 banked ROM read: $0000–$3FFF is bank 0, $4000–$7FFF is the 5-bit
    /// bank register with the 0→1 translation (Pan Docs "MBC1"). Out-of-range
    /// banks mirror the ROM.
    fn read_rom(&self, addr: u16) -> u8 {
        if !self.mbc1 {
            let i = if self.rom.len() >= 0x8000 {
                addr as usize
            } else {
                (addr & 0x3FFF) as usize // 32KB cart mirrors
            };
            return *self.rom.get(i).unwrap_or(&0);
        }
        let bank = if addr < 0x4000 {
            0
        } else {
            let b = self.rom_bank & 0x1F;
            if b == 0 {
                1
            } else {
                b as usize
            }
        };
        let off = bank * 0x4000 + (addr & 0x3FFF) as usize;
        if self.rom.is_empty() {
            0
        } else {
            self.rom[off % self.rom.len()]
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.read_rom(addr),
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize],
            0xA000..=0xBFFF => OPEN_BUS, // no cart RAM on the M3a carts
            0xC000..=0xFDFF => self.wram[(addr & 0x1FFF) as usize],
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize],
            0xFEA0..=0xFEFF => OPEN_BUS,
            0xFF00..=0xFF7F => {
                if addr == 0xFF00 {
                    self.read_joypad()
                } else if addr == 0xFF44 && self.log_mode {
                    0x90 // log mode: LY reads $90 (M7a)
                } else {
                    self.io[(addr - 0xFF00) as usize]
                }
            }
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            _ => self.ie, // $FFFF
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
        match addr {
            0x0000..=0x7FFF => {
                // MBC1 control registers (Pan Docs "MBC1"); ROM writes are
                // otherwise ignored.
                if self.mbc1 {
                    match addr {
                        0x0000..=0x1FFF => {
                            self.ram_on = (v & 0x0F) == 0x0A;
                            self.rom_bank = v & 0x1F;
                        }
                        0x2000..=0x3FFF => self.rom_bank = v & 0x1F,
                        0x4000..=0x5FFF => self.rom_bank_hi = v & 3,
                        _ => self.mode1 = v & 1 != 0,
                    }
                }
            }
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize] = v,
            0xA000..=0xBFFF => {} // no cart RAM
            0xC000..=0xFDFF => self.wram[(addr & 0x1FFF) as usize] = v,
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize] = v,
            0xFEA0..=0xFEFF => {}
            0xFF00..=0xFF7F => {
                let o = (addr - 0xFF00) as usize;
                match o {
                    0x04 => {
                        self.io[0x04] = 0; // writing DIV resets it
                        self.div_acc = 0;
                    }
                    0x01 => self.io[o] = v, // SB holds the character
                    0x02 => {
                        self.io[o] = v;
                        if v & 0x80 != 0 {
                            // SC bit7: start the transfer — the SB byte
                            // leaves (GOAL.md / Blargg's readme: character
                            // to SB, then $81 to SC).
                            self.serial_out.push(self.io[0x01]);
                            self.io[0x0F] |= 0x08; // serial interrupt request
                        }
                    }
                    _ => self.io[o] = v,
                }
            }
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = v,
            _ => self.ie = v, // $FFFF
        }
    }

    /// DIV runs at 1/16384 Hz: one tick per 256 CPU cycles.
    pub fn tick(&mut self, cycles: u32) {
        self.div_acc += cycles;
        while self.div_acc >= 256 {
            self.div_acc -= 256;
            self.io[0x04] = self.io[0x04].wrapping_add(1);
        }
        if self.io[0x07] & 0x04 != 0 {
            let period = TIMER_PERIODS[(self.io[0x07] & 3) as usize];
            self.tima_acc += cycles;
            while self.tima_acc >= period {
                self.tima_acc -= period;
                let t = self.io[0x05].wrapping_add(1);
                if t == 0 {
                    self.io[0x0F] |= 0x04; // timer interrupt request
                    self.io[0x05] = self.io[0x06]; // reload TMA
                } else {
                    self.io[0x05] = t;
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
