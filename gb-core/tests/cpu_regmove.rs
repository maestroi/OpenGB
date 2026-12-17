//! LD r,r' operand order (Pan Docs opcode table: 01 rrr sss — rrr =
//! destination, bits 3–5; sss = source, bits 0–2). Regression: the decoder
//! used to swap the two fields, so `LD A,B` ran as `LD B,A` and the fill loop
//! in dmg-acid2 never terminated.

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
fn ld_a_b_copies_b_into_a_not_the_other_way() {
    // LD B,$11; LD A,$33; LD A,B → A=$11, B unchanged, C untouched.
    // The swapped decoder ran `LD B,A` instead: B would become $33.
    let mut gb = Gb::new(&synth_rom(&[0x06, 0x11, 0x3E, 0x33, 0x0E, 0x22, 0x78]));
    gb.step(28); // 8+8+8+4
    let c = gb.cpu();
    assert_eq!(c.a, 0x11, "LD A,B must copy B into A");
    assert_eq!(c.b, 0x11);
    assert_eq!(c.c, 0x22);
    assert_eq!(c.pc, 0x0107);
}

#[test]
fn ld_h_a_writes_h_not_a() {
    // LD A,$55; LD H,A → H=$55 and A stays $55; swapped decoder would run
    // `LD A,H` (A would become the post-boot H=$01).
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x55, 0x67]));
    gb.step(12); // 8+4
    let c = gb.cpu();
    assert_eq!(c.h, 0x55, "LD H,A must write H");
    assert_eq!(c.a, 0x55);
}
