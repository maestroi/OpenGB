//! Ground-truth tests for the cartridge header (M1): real committed ROMs
//! (roms/dmg-acid2.gb, roms/libbet.gb, sha1-verified against REFERENCES.md)
//! plus synthetic headers built from the documented Pan Docs layout.
//!
//! GB_TEST_ROM=<file> redirects every ROM read, so the check can be pointed
//! at a deliberately wrong input and seen to fail.

use gb_core::cartridge::{CartKind, Cartridge, CartridgeError};
use std::path::PathBuf;

fn rom_bytes(name: &str) -> Vec<u8> {
    let default = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../roms")
        .join(name);
    let path = std::env::var("GB_TEST_ROM")
        .map(PathBuf::from)
        .unwrap_or(default);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Header values read out of the real dmg-acid2.gb (independent python dump,
/// 2026-12-17): title DMG-ACID2, type $00, ROM code $00 (32KB), RAM $00,
/// checksum $9F valid, $0143 = $00 (no colour flag).
#[test]
fn acid2_header_matches_rom() {
    let cart = Cartridge::load(&rom_bytes("dmg-acid2.gb")).expect("dmg-acid2 loads");
    assert_eq!(cart.title(), "DMG-ACID2");
    assert_eq!(cart.kind(), CartKind::RomOnly);
    assert_eq!(cart.sizes(), (32 * 1024, 0));
    assert!(cart.checksum_ok());
}

/// Real libbet.gb: title LIBBET with the colour flag $80 at $0143 (title is
/// then $0134–$0142), type $00, 32KB, checksum $E4 valid.
#[test]
fn libbet_header_matches_rom() {
    let cart = Cartridge::load(&rom_bytes("libbet.gb")).expect("libbet loads");
    assert_eq!(cart.title(), "LIBBET");
    assert_eq!(cart.kind(), CartKind::RomOnly);
    assert_eq!(cart.sizes(), (32 * 1024, 0));
    assert!(cart.checksum_ok());
}

fn synthetic_header(
    title: &str,
    kind_byte: u8,
    rom_code: u8,
    ram_code: u8,
    checksum: Option<u8>,
) -> Vec<u8> {
    let mut b = vec![0u8; 512];
    b[0x0134..0x0134 + title.len()].copy_from_slice(title.as_bytes());
    b[0x0143] = 0x80; // colour flag, as libbet/cpu_instrs use
    b[0x0147] = kind_byte;
    b[0x0148] = rom_code;
    b[0x0149] = ram_code;
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = checksum.unwrap_or(x);
    b
}

#[test]
fn too_small_is_an_error() {
    assert_eq!(
        Cartridge::load(&[0u8; 0x14F]).unwrap_err(),
        CartridgeError::TooSmall
    );
}

#[test]
fn unsupported_type_is_an_error() {
    let b = synthetic_header("BADTYPE", 0x05, 0x00, 0x00, None); // MBC2: unsupported here
    assert_eq!(
        Cartridge::load(&b).unwrap_err(),
        CartridgeError::Unsupported(0x05)
    );
}

#[test]
fn bad_header_checksum_is_reported() {
    let good = synthetic_header("TESTCART", 0x01, 0x00, 0x00, None);
    let stored = good[0x014D];
    let bad = synthetic_header("TESTCART", 0x01, 0x00, 0x00, Some(stored.wrapping_add(1)));
    assert!(Cartridge::load(&good).unwrap().checksum_ok());
    assert!(!Cartridge::load(&bad).unwrap().checksum_ok());
}

#[test]
fn mbc1_type_and_sizes() {
    let b = synthetic_header("TESTCART", 0x01, 0x03, 0x02, None); // 256KB ROM, 8KB RAM
    let cart = Cartridge::load(&b).unwrap();
    assert_eq!(cart.title(), "TESTCART");
    assert_eq!(cart.kind(), CartKind::Mbc1);
    assert_eq!(cart.sizes(), (256 * 1024, 8 * 1024));
}
