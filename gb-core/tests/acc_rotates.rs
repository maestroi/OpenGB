//! Accumulator rotates (M5a): RLCA/RRCA/RLA/RRA and RRC r. Blargg's
//! update_crc (01-special) is built from `srl b; rr c; rr d; rra` — with
//! RRA a NOP the CRC diverges and every checksum test fails. Hand-computed
//! Pan Docs values: rotates clear Z/N/H, set C from the shifted-out bit;
//! RLA/RRA take the old C into bit 0/bit 7.

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

/// Minimal 32KB ROM-ONLY image with `code` at $0100 and a valid header.
fn synth_rom(code: &[u8]) -> Cartridge {
    let mut rom = vec![0u8; 0x8000];
    rom[0x147] = 0x00; // ROM ONLY
    rom[0x148] = 0x00; // 32KB
    rom[0x149] = 0x00; // no RAM
    rom[0x100..0x100 + code.len()].copy_from_slice(code);
    let mut x = 0u8;
    for &b in &rom[0x134..0x14D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    rom[0x14D] = x;
    Cartridge::load(&rom).expect("valid synthetic cart")
}

#[test]
fn rlca_rotates_through_bit0() {
    // LD A,$81; RLCA -> A=$03, C=1, Z/N/H=0 -> F=$10. 8+4 cycles.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x81, 0x07]));
    gb.step(12);
    let c = gb.cpu();
    assert_eq!(c.a, 0x03);
    assert_eq!(c.f, 0x10, "C from old bit 7, Z/N/H cleared");
}

#[test]
fn rrca_rotates_into_bit7() {
    // LD A,$81; RRCA -> A=$C0, C=1 -> F=$10.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x81, 0x0F]));
    gb.step(12);
    let c = gb.cpu();
    assert_eq!(c.a, 0xC0);
    assert_eq!(c.f, 0x10);
}

#[test]
fn rla_takes_carry_into_bit0() {
    // LD A,$81; SCF (C=1); RLA -> A=$03, C=1 (old bit 7 out).
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x81, 0x37, 0x17]));
    gb.step(8 + 4 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0x03);
    assert_eq!(c.f, 0x10);
}

#[test]
fn rra_takes_carry_into_bit7() {
    // LD A,$81; CCF (post-boot C=1 -> C=0); RRA -> A=$40 (bit 7 = old C = 0),
    // C=1 (old bit 0 out) -> F=$10.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x81, 0x3F, 0x1F]));
    gb.step(8 + 4 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0x40);
    assert_eq!(c.f, 0x10);
}

#[test]
fn rrc_rotates_carry_into_bit7() {
    // LD B,$81; RRC B (CB 08) -> B=$C0, C=1, Z/N/H=0 -> F=$10.
    let mut gb = Gb::new(&synth_rom(&[0x06, 0x81, 0xCB, 0x08]));
    gb.step(8 + 4);
    let c = gb.cpu();
    assert_eq!(c.b, 0xC0, "RRC moves old bit 0 to bit 7");
    assert_eq!(c.f, 0x10);
}
