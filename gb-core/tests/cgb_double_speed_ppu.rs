//! M4b ground truth: double speed halves the PPU rate (Pan Docs "CGB
//! Registers" $FF4D / GOAL.md "Double speed": with the speed switch on, the
//! CPU, timer, divider and serial run twice per real time while the PPU and
//! video DMA do not — the PPU advances t/2 per t CPU cycles). LY is the
//! observable: the same CPU-cycle budget moves LY about half as far after
//! KEY1+STOP than at normal speed. Expected values are the documented
//! semantics, not this build's output.

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

fn speed_rom(double: bool) -> Vec<u8> {
    let mut bytes = vec![0u8; 0x4000];
    bytes[0x0143] = 0x80; // colour cartridge
    bytes[0x0147] = 0x00; // ROM ONLY
    bytes[0x0148] = 0x00; // 32 KiB
    bytes[0x0149] = 0x00; // no RAM
                          // $0100: jp $0150
    bytes[0x0100] = 0xC3;
    bytes[0x0101] = 0x50;
    bytes[0x0102] = 0x01;
    // $0150: [ld a,$01 ; ldh ($FF4D),a ; stop ; nop] ; jr $0150 (spin)
    let mut code = vec![0x18, 0xFE];
    if double {
        let pre = [0x3E, 0x01, 0xE0, 0x4D, 0x10, 0x00];
        code.splice(0..0, pre);
    }
    bytes[0x0150..0x0150 + code.len()].copy_from_slice(&code);
    bytes
}

#[test]
fn ppu_advances_half_rate_in_double_speed() {
    // Normal speed: 70000 CPU cycles ≈ 153 lines of PPU.
    let cart = Cartridge::load(&speed_rom(false)).expect("loads");
    let mut gb = Gb::new(&cart);
    gb.step(70000);
    let ly_normal = gb.mmu().io_get(0x44);
    // Double speed: budget plus the 8200-cycle STOP pause the PPU still
    // burns; the PPU covers half the CPU cycles ≈ 85 lines.
    let cart = Cartridge::load(&speed_rom(true)).expect("loads");
    let mut gb = Gb::new(&cart);
    gb.step(78200);
    let ly_double = gb.mmu().io_get(0x44);
    assert!(
        ly_double < ly_normal,
        "the PPU is slower in double speed (LY ${:02X} vs ${:02X})",
        ly_double,
        ly_normal
    );
    // ~85 lines (± phase); a full-rate PPU would read ≈171 mod 154 = 17
    // and fail this range.
    assert!(
        (80..=90).contains(&ly_double),
        "LY advanced about half as far: ${:02X} (normal ${:02X})",
        ly_double,
        ly_normal
    );
}
