//! MMU: address map + DMG I/O registers (Pan Docs memory map). Pure: no I/O.
//!
//! M3a scope: ROM ONLY carts (roms/dmg-acid2.gb, roms/libbet.gb are 32KB).
//! MBC1 banking lands with the CPU test ROMs (M5); writes to $0000–$1FFF are
//! ignored until then. Joypad reads report "no buttons pressed"; real keys
//! arrive with the terminal UI (M4).

/// Cartridge RAM / open-bus read value when nothing is mapped there.
const OPEN_BUS: u8 = 0xFF;

pub struct Mmu {
    rom: Vec<u8>,
    vram: [u8; 0x2000],
    wram: [u8; 0x2000], // 8KB DMG WRAM; $C000–$FDFF mirrors $C000–$DFFF
    hram: [u8; 0x7F],
    io: [u8; 0x80],
    oam: [u8; 0xA0],
    ie: u8,
    div_acc: u32,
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
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                let i = if self.rom.len() >= 0x8000 {
                    addr as usize
                } else {
                    (addr & 0x3FFF) as usize // 32KB cart mirrors
                };
                *self.rom.get(i).unwrap_or(&0)
            }
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize],
            0xA000..=0xBFFF => OPEN_BUS, // no cart RAM on the M3a carts
            0xC000..=0xFDFF => self.wram[(addr & 0x1FFF) as usize],
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize],
            0xFEA0..=0xFEFF => OPEN_BUS,
            0xFF00..=0xFF7F => {
                if addr == 0xFF00 {
                    (self.io[0] & 0x30) | 0x0F // buttons active-low, none pressed
                } else {
                    self.io[(addr - 0xFF00) as usize]
                }
            }
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            _ => self.ie, // $FFFF
        }
    }

    pub fn write(&mut self, addr: u16, v: u8) {
        match addr {
            0x0000..=0x7FFF => {} // ROM (MBC control ignored until M5)
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize] = v,
            0xA000..=0xBFFF => {} // no cart RAM
            0xC000..=0xFDFF => self.wram[(addr & 0x1FFF) as usize] = v,
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize] = v,
            0xFEA0..=0xFEFF => {}
            0xFF00..=0xFF7F => {
                let o = (addr - 0xFF00) as usize;
                if o == 0x04 {
                    self.io[0x04] = 0; // writing DIV resets it
                    self.div_acc = 0;
                } else {
                    self.io[o] = v;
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
