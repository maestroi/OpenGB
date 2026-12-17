//! CP flag semantics (M5a) against Pan Docs ("CP r" / "CP n"): Z is set
//! when A equals the operand — regardless of A being zero — N=1, and H/C
//! as in SUB. Blargg's 01-special fails here first ("JR negative": its
//! `cp 2` with A=$02 must set Z). Hand-computed documented values.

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
fn cp_equal_nonzero_sets_z() {
    // LD B,$02; LD A,$02; CP B -> A unchanged, Z=1, N=1 -> F=$C0.
    let mut gb = Gb::new(&synth_rom(&[0x06, 0x02, 0x3E, 0x02, 0xB8]));
    gb.step(8 + 8 + 4);
    let c = gb.cpu();
    assert_eq!(c.a, 0x02, "CP must not change A");
    assert_eq!(c.f, 0xC0, "Z=1 N=1 for equal operands (A is not zero)");
}

#[test]
fn cp_zero_versus_nonzero_clears_z() {
    // LD B,$01; LD A,$00; CP B -> A=$00 but Z=0 (0 != 1), N=1, H=1, C=1.
    let mut gb = Gb::new(&synth_rom(&[0x06, 0x01, 0x3E, 0x00, 0xB8]));
    gb.step(8 + 8 + 4);
    let c = gb.cpu();
    assert_eq!(c.f, 0x70, "Z=0 N=1 H=1 C=1: A=$00 vs B=$01 are not equal");
}

#[test]
fn cp_imm_equal_sets_z() {
    // LD A,$05; CP $05 -> Z=1, N=1 -> F=$C0.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x05, 0xFE, 0x05]));
    gb.step(8 + 8);
    let c = gb.cpu();
    assert_eq!(c.f, 0xC0, "immediate CP with equal operands sets Z");
}
