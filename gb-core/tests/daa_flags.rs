//! DAA against hardware semantics (SameBoy-verified; Blargg's 01-special
//! DAA test is the ground truth — its CRC covers all 256x16 inputs).
//! Key deviations from a naive 8-bit implementation:
//!  - the >$9F test sees the UNWRAPPED value (A=$FA -> $160 -> A=$60, C=1),
//!  - with N=1 a set C subtracts $60 as well (A=$FE,C=1 -> $9E),
//!  - with N=1 only H (not the low nibble) triggers the -6.
//!
//! Hand-computed; C is never cleared by DAA, only set or left alone.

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
fn daa_add_no_wrap() {
    // LD A,$FA; DAA: low>9 -> +6 = $100 (unwrapped); >$9F -> +$60 = $160.
    // A=$60, C=1 (bit 8 of the 16-bit result), Z=0, N=0, H=0 -> F=$50.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0xFA, 0x27]));
    gb.step(8 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0x60);
    assert_eq!(c.f, 0x10, "N=0: only C set");
}

#[test]
fn daa_sub_carry_subtracts_60() {
    // LD A,$0F; LD B,$10; SCF; SBC A,B -> A=$FE, N=1, H=0, C=1.
    // DAA: C=1 -> A -= $60 -> $9E; C stays 1; Z=0 -> F=$50.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x0F, 0x06, 0x10, 0x37, 0x98, 0x27]));
    gb.step(8 + 8 + 4 + 4 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0x9E);
    assert_eq!(c.f, 0x50);
}

#[test]
fn daa_sub_ignores_low_nibble() {
    // LD A,$0B; SBC A,$00 — post-boot C=1 is consumed: A=$0A, no borrow ->
    // C=0, N=1, H=0. DAA with N=1: H=0 -> no -6 even though the low nibble
    // is > 9. A stays $0A, Z=0, F=$40.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x0B, 0xDE, 0x00, 0x27]));
    gb.step(8 + 8 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0x0A);
    assert_eq!(c.f, 0x40);
}

#[test]
fn daa_sub_minus6_keeps_carry() {
    // LD A,$10; LD B,$0B; SBC A,B — post-boot C=1 is consumed:
    // A=$04, N=1, H=1, C=0 (0x10 >= 0x0B+1, no final borrow).
    // DAA: -6 underflows; the 8-bit result wraps to $FE and C stays 0
    // (DAA never clears C, and a masked -6 cannot set it).
    // A=$FE, Z=0, F=$40.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x10, 0x06, 0x0B, 0x98, 0x27]));
    gb.step(8 + 8 + 4 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0xFE);
    assert_eq!(c.f, 0x40, "C must stay 0 through the -6 wrap");
}

#[test]
fn daa_add_carry_only() {
    // LD A,$00; SCF (C=1, N=0, H=0, Z=0); DAA: low=0, H=0 -> no +6;
    // C=1 -> +$60 -> A=$60; C stays 1 -> F=$50.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x00, 0x37, 0x27]));
    gb.step(8 + 4 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0x60);
    assert_eq!(c.f, 0x10, "N=0: only C set");
}
