//! M5: cartridge RAM survives a restart via the raw `.sav` image. The
//! core half is byte-for-byte: `Gb::load_cart_ram` / `Gb::cart_ram` copy
//! the whole $A000–$BFFF backing store (all RAM banks, header $0149
//! size), a wrong-size load is rejected without touching RAM, and
//! `Cartridge::has_battery` follows the $0147 type (types ending
//! `+BATTERY`).

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

fn cart(type_byte: u8, ram_code: u8) -> Cartridge {
    let mut b = vec![0u8; 32 * 1024];
    b[0x0134..0x0134 + "BATTEST".len()].copy_from_slice(b"BATTEST");
    b[0x0147] = type_byte;
    b[0x0148] = 0x00; // 32 KiB ROM
    b[0x0149] = ram_code;
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    Cartridge::load(&b).expect("synthetic cart loads")
}

#[test]
fn battery_types_are_exactly_the_plus_battery_codes() {
    // Pan Docs $0147: $03 MBC1+RAM+BATTERY, $0F/$13 MBC3 with battery,
    // $1B/$1E MBC5 with battery. RAM-only / plain types have no battery.
    for (code, want) in [
        (0x00, false),
        (0x01, false),
        (0x02, false),
        (0x03, true),
        (0x0F, true),
        (0x10, false),
        (0x11, false),
        (0x12, false),
        (0x13, true),
        (0x19, false),
        (0x1A, false),
        (0x1B, true),
        (0x1C, false),
        (0x1D, false),
        (0x1E, true),
    ] {
        assert_eq!(cart(code, 0x03).has_battery(), want, "type ${code:02X}");
    }
}

#[test]
fn cart_ram_round_trips_byte_for_byte() {
    let mut gb = Gb::new(&cart(0x03, 0x03)); // 32 KiB RAM
    let mut image = vec![0u8; 32 * 1024];
    for (i, b) in image.iter_mut().enumerate() {
        *b = (i * 31 + 7) as u8;
    }
    assert!(gb.load_cart_ram(&image), "32 KiB load accepted");
    assert_eq!(gb.cart_ram(), image.as_slice());
    // The loaded bytes are visible through the $A000 window once RAM
    // is enabled (bank 0).
    gb.mmu_mut().write(0x0000, 0x0A);
    assert_eq!(gb.mmu().read(0xA000), image[0]);
    assert_eq!(gb.mmu().read(0xBFFF), image[0x1FFF]);
    // And a write through the window lands in the saved image.
    gb.mmu_mut().write(0xA000, 0x99);
    assert_eq!(gb.cart_ram()[0], 0x99);
}

#[test]
fn wrong_size_load_is_rejected_and_leaves_ram_untouched() {
    let mut gb = Gb::new(&cart(0x03, 0x02)); // 8 KiB RAM
    assert_eq!(gb.cart_ram().len(), 8192);
    assert!(!gb.load_cart_ram(&[0x55u8; 100]), "100 bytes rejected");
    assert!(!gb.load_cart_ram(&[0x55u8; 32768]), "32 KiB rejected");
    assert!(
        gb.cart_ram().iter().all(|&b| b == 0xFF),
        "fresh RAM untouched by rejected loads"
    );
}
