//! PUSH AF / POP AF (opcodes $F5/$F1), M5a — what Blargg's 01-special tests
//! ("POP AF" is one of its failure strings). Ground truth: Pan Docs semantics
//! — PUSH AF stores A then F below SP, POP AF restores them with F's lower
//! nibble read as 0. Values hand-computed from the documented semantics,
//! never from this program's own output.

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
fn push_af_stores_a_then_f_below_sp() {
    // Post-boot A=$01 F=$B0 SP=$FFFE. LD A,$12; PUSH AF -> [$FFFD]=$12 (A),
    // [$FFFC]=$B0 (F), SP=$FFFC.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x12, 0xF5]));
    gb.step(24); // LD A,imm (8) + PUSH AF (16)
    assert_eq!(gb.mmu().read(0xFFFD), 0x12, "A goes on top");
    assert_eq!(gb.mmu().read(0xFFFC), 0xB0, "F below A");
    assert_eq!(gb.cpu().sp, 0xFFFC);
}

#[test]
fn pop_af_restores_a_and_f() {
    // LD A,$12; PUSH AF; LD A,$00; OR A (F=$80); POP AF -> the pushed
    // A=$12/F=$B0 come back, not the clobbered $00/$80, SP=$FFFE.
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x12, 0xF5, 0x3E, 0x00, 0xB7, 0xF1]));
    gb.step(48); // 8 + 16 + 8 + 4 + 12
    let c = gb.cpu();
    assert_eq!((c.a, c.f, c.sp), (0x12, 0xB0, 0xFFFE));
}

#[test]
fn pop_af_reads_f_lower_nibble_as_zero() {
    // $FFFF is IE and $FFFE is WRAM (both $00 post-boot): put $B6 at $FFFF
    // and $37 at $FFFE, then POP AF -> A=$B6, F=$30 (lower nibble reads 0,
    // Pan Docs: F's lower 4 bits are always 0), SP=$0000.
    // 21 FF FF | 3E B6 | 32 | 21 FE FF | 3E 37 | 32 | F1
    let code = [
        0x21, 0xFF, 0xFF, 0x3E, 0xB6, 0x32, 0x21, 0xFE, 0xFF, 0x3E, 0x37, 0x32, 0xF1,
    ];
    let mut gb = Gb::new(&synth_rom(&code));
    gb.step(68); // 12+8+8 + 12+8+8 + 12
    let c = gb.cpu();
    assert_eq!(c.a, 0xB6);
    assert_eq!(c.f, 0x30, "Pan Docs: F's lower 4 bits read as 0");
    assert_eq!(c.sp, 0x0000);
}
