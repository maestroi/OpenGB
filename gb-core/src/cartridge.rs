//! Cartridge header: load a .gb image, expose title / type / sizes / header
//! checksum. Pure: no I/O (the caller hands us the bytes).
//!
//! Header layout per Pan Docs "The Cartridge Header" and GOAL.md: title at
//! $0134–$0143 ($00-padded; $0143 is the colour flag on newer carts, so the
//! title is then $0134–$0142), type at $0147, ROM size code at $0148, RAM
//! size code at $0149, header checksum at $014D over $0134–$014C
//! (`x = x - byte - 1` per byte).

/// Smallest file that can hold a cartridge header.
const HEADER_MIN: usize = 0x0150;
const TITLE_START: usize = 0x0134;
const TYPE: usize = 0x0147;
const ROM_SIZE: usize = 0x0148;
const RAM_SIZE: usize = 0x0149;
const CHECKSUM: usize = 0x014D;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartKind {
    RomOnly,
    Mbc1,
    Mbc3,
    Mbc5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartridgeError {
    /// File too small to hold a cartridge header (needs $0150 bytes).
    TooSmall,
    /// Cartridge type ($0147) or size code ($0148/$0149) not supported here.
    Unsupported(u8),
}

#[derive(Debug, Clone)]
pub struct Cartridge {
    bytes: Vec<u8>,
    title: String,
    kind: CartKind,
    /// Raw $0147 code: MBC5 names differ inside one CartKind (RAM /
    /// battery / rumble suffixes), so the exact code is kept for
    /// `type_name()`.
    type_byte: u8,
    rom_bytes: u32,
    ram_bytes: u32,
    checksum_ok: bool,
    /// $0143 bit 7: the game asks for the colour hardware (Pan Docs, "The
    /// Cartridge Header": $80 = works on both, $C0 = colour only; the
    /// hardware treats both the same, bit 7 decides).
    color: bool,
}

fn kind_of(b: u8) -> Option<CartKind> {
    Some(match b {
        0x00 => CartKind::RomOnly,
        0x01..=0x03 => CartKind::Mbc1,
        0x0F..=0x13 => CartKind::Mbc3,
        0x19..=0x1E => CartKind::Mbc5,
        _ => return None,
    })
}

fn rom_size(code: u8) -> Option<u32> {
    Some(match code {
        0x00 => 32 * 1024,
        0x01 => 64 * 1024,
        0x02 => 128 * 1024,
        0x03 => 256 * 1024,
        0x04 => 512 * 1024,
        0x05 => 1024 * 1024,
        0x06 => 2 * 1024 * 1024,
        0x07 => 4 * 1024 * 1024,
        0x08 => 8 * 1024 * 1024,
        _ => return None,
    })
}

fn ram_size(code: u8) -> Option<u32> {
    Some(match code {
        0x00 => 0,
        0x01 => 2 * 1024,
        0x02 => 8 * 1024,
        0x03 => 32 * 1024,
        0x04 => 128 * 1024,
        0x05 => 64 * 1024,
        _ => return None,
    })
}

fn title_of(bytes: &[u8]) -> String {
    // $0143 non-zero is the colour flag: title then ends at $0142 inclusive.
    let end = if bytes[0x0143] != 0 { 0x0143 } else { 0x0144 };
    let raw = &bytes[TITLE_START..end];
    let len = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..len]).into_owned()
}

fn header_checksum_ok(bytes: &[u8]) -> bool {
    let mut x = 0u8;
    for &b in &bytes[TITLE_START..CHECKSUM] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    x == bytes[CHECKSUM]
}

impl Cartridge {
    /// Parse a .gb image (the whole file; banking maps it later). Errors on a
    /// file too small for a header or an unsupported type/size code — never
    /// panics.
    pub fn load(bytes: &[u8]) -> Result<Cartridge, CartridgeError> {
        if bytes.len() < HEADER_MIN {
            return Err(CartridgeError::TooSmall);
        }
        let kind = kind_of(bytes[TYPE]).ok_or(CartridgeError::Unsupported(bytes[TYPE]))?;
        let rom_bytes =
            rom_size(bytes[ROM_SIZE]).ok_or(CartridgeError::Unsupported(bytes[ROM_SIZE]))?;
        let ram_bytes =
            ram_size(bytes[RAM_SIZE]).ok_or(CartridgeError::Unsupported(bytes[RAM_SIZE]))?;
        Ok(Cartridge {
            bytes: bytes.to_vec(),
            title: title_of(bytes),
            kind,
            type_byte: bytes[TYPE],
            rom_bytes,
            ram_bytes,
            checksum_ok: header_checksum_ok(bytes),
            color: bytes[0x0143] & 0x80 != 0,
        })
    }

    /// True when the cartridge asks for the colour hardware ($0143 bit 7,
    /// GOAL.md "Facts about the target").
    pub fn color(&self) -> bool {
        self.color
    }

    /// Cartridge bytes as loaded (for the MMU to map later).
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Title, $00-padded upper-case ASCII, colour flag excluded (GOAL.md).
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn kind(&self) -> CartKind {
        self.kind
    }

    /// Full cartridge-type name (Pan Docs "The Cartridge Header", $0147).
    /// MBC1 codes $01/$02/$03 name `MBC1` / `MBC1+RAM` /
    /// `MBC1+RAM+BATTERY`; MBC5 codes carry RAM / battery / rumble
    /// suffixes; MBC3 codes $0F/$10/$13 name the battery/RAM variants
    /// this project supports (acceptance-m3: $0F and $13 are
    /// `MBC3+RAM+BATTERY`, $10 is `MBC3+RAM`); other kinds report the
    /// bare kind name.
    pub fn type_name(&self) -> &'static str {
        match self.type_byte {
            0x01 => "MBC1",
            0x02 => "MBC1+RAM",
            0x03 => "MBC1+RAM+BATTERY",
            0x0F | 0x13 => "MBC3+RAM+BATTERY",
            0x10 | 0x12 => "MBC3+RAM",
            0x11 => "MBC3",
            0x19 => "MBC5",
            0x1A => "MBC5+RAM",
            0x1B => "MBC5+RAM+BATTERY",
            0x1C => "MBC5+RUMBLE",
            0x1D => "MBC5+RUMBLE+RAM",
            0x1E => "MBC5+RUMBLE+RAM+BATTERY",
            _ => match self.kind {
                CartKind::RomOnly => "ROM ONLY",
                CartKind::Mbc1 => "MBC1",
                CartKind::Mbc3 => "MBC3",
                CartKind::Mbc5 => "MBC5",
            },
        }
    }

    /// (ROM bytes, RAM bytes) from the size codes at $0148/$0149.
    pub fn sizes(&self) -> (u32, u32) {
        (self.rom_bytes, self.ram_bytes)
    }

    /// Battery-backed cartridge RAM: the $0147 codes whose names end in
    /// `+BATTERY` (Pan Docs "The Cartridge Header"): $03 MBC1+RAM+BATTERY,
    /// $0F/$13 MBC3 with battery, $1B/$1E MBC5 with battery. Only these
    /// write a `.sav` on quit and load one on start (GOAL.md).
    pub fn has_battery(&self) -> bool {
        matches!(self.type_byte, 0x03 | 0x0F | 0x13 | 0x1B | 0x1E)
    }

    /// Header checksum at $014D over $0134–$014C matches.
    pub fn checksum_ok(&self) -> bool {
        self.checksum_ok
    }
}
