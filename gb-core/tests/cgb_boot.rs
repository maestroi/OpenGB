//! M4 ground truth: a colour cartridge ($0143 bit 7 set) boots with the CGB
//! start values — GOAL.md "Facts about the target" (Pan Docs, "Power-Up
//! Sequence", CGB column): A=$11, F has only Z set ($80), B=$00, C=$00,
//! D=$FF, E=$56, H=$00, L=$0D, PC=$0100, SP=$FFFE. A grey cartridge keeps
//! the DMG values. Expected values come from the docs, not from this build.

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

/// Minimal 32 KiB ROM-only header with the given $0143 colour flag.
fn cart(color_flag: u8) -> Cartridge {
    let mut bytes = vec![0u8; 0x4000];
    bytes[0x0143] = color_flag;
    bytes[0x0147] = 0x00; // ROM ONLY
    bytes[0x0148] = 0x00; // 32 KiB
    bytes[0x0149] = 0x00; // no RAM
    Cartridge::load(&bytes).expect("loads")
}

#[test]
fn colour_cart_boots_with_cgb_registers() {
    let cart = cart(0x80);
    assert!(cart.color(), "$0143 bit 7 set is the colour flag");
    let gb = Gb::new(&cart);
    let cpu = gb.cpu();
    assert_eq!(
        cpu.a, 0x11,
        "A=$11 tells the game it is on a colour console"
    );
    assert_eq!(cpu.f, 0x80, "F has only Z set");
    assert_eq!(cpu.b, 0x00);
    assert_eq!(cpu.c, 0x00);
    assert_eq!(cpu.d, 0xFF);
    assert_eq!(cpu.e, 0x56);
    assert_eq!(cpu.h, 0x00);
    assert_eq!(cpu.l, 0x0D);
    assert_eq!(cpu.pc, 0x0100);
    assert_eq!(cpu.sp, 0xFFFE);
}

#[test]
fn grey_cart_keeps_dmg_registers() {
    let cart = cart(0x00);
    assert!(!cart.color());
    let gb = Gb::new(&cart);
    let cpu = gb.cpu();
    assert_eq!(cpu.a, 0x01);
    assert_eq!(cpu.f, 0xB0);
    assert_eq!(cpu.c, 0x13);
    assert_eq!(cpu.e, 0xD8);
    assert_eq!(cpu.h, 0x01);
    assert_eq!(cpu.l, 0x4D);
    assert_eq!(cpu.pc, 0x0100);
    assert_eq!(cpu.sp, 0xFFFE);
}
