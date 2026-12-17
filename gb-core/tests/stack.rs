//! End-to-end stack tests (M3a): post-boot state, real execution over the
//! documented instruction semantics (Pan Docs), framebuffer size. Values come
//! from GOAL.md's post-boot register list and hand-computed Pan Docs ALU
//! vectors, never from this program's own output.

use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};

fn acid2() -> Cartridge {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb");
    Cartridge::load(&std::fs::read(path).expect("read roms/dmg-acid2.gb")).expect("valid cart")
}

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
fn post_boot_registers_match_goal() {
    let gb = Gb::new(&acid2());
    let c = gb.cpu();
    assert_eq!((c.a, c.f), (0x01, 0xB0));
    assert_eq!((c.b, c.c), (0x00, 0x13));
    assert_eq!((c.d, c.e), (0x00, 0xD8));
    assert_eq!((c.h, c.l), (0x01, 0x4D));
    assert_eq!(c.sp, 0xFFFE);
    assert_eq!(c.pc, 0x0100);
}

#[test]
fn add_imm_halfcarry_vector() {
    // LD A,$0F; ADD A,$01 -> A=$10, H=1 only (0xF+1 carries out of bit 3).
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0x0F, 0xC6, 0x01]));
    gb.step(16); // LD A,imm (8) + ADD A,imm (8)
    let c = gb.cpu();
    assert_eq!(c.a, 0x10);
    assert_eq!(c.f, 0x20); // Z=0 N=0 H=1 C=0
    assert_eq!(c.pc, 0x0104);
}

#[test]
fn inc_wrap_keeps_carry_flag() {
    // LD A,$FF; INC A -> A=$00, Z=1, H=1 (F+1 overflows nibble), C preserved
    // from the post-boot $B0 (C=1).
    let mut gb = Gb::new(&synth_rom(&[0x3E, 0xFF, 0x3C]));
    gb.step(16);
    let c = gb.cpu();
    assert_eq!(c.a, 0x00);
    assert_eq!(c.f, 0xB0);
}

#[test]
fn acid2_executes_past_entry() {
    let mut gb = Gb::new(&acid2());
    gb.step(CYCLES_PER_FRAME);
    assert_ne!(gb.cpu().pc, 0x0100, "CPU did not execute any instruction");
}

#[test]
fn frame_buffer_is_160x144() {
    let gb = Gb::new(&acid2());
    assert_eq!(gb.frame_buffer().len(), 160 * 144);
}
