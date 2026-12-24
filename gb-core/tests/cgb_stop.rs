//! M4 ground truth: STOP on a colour console (Pan Docs "CGB Registers"
//! $FF4D, GOAL.md "Double speed"): with the speed switch armed, STOP toggles
//! double speed and the CPU stops for 2050 M-cycles, then execution resumes
//! at the next instruction — STOP is not HALT. Expected values are the
//! documented register semantics, not this build's output.

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

#[test]
fn stop_pauses_then_resumes_and_toggles_speed() {
    let mut bytes = vec![0u8; 0x4000];
    bytes[0x0143] = 0x80; // colour cartridge
    bytes[0x0147] = 0x00; // ROM ONLY
    bytes[0x0148] = 0x00; // 32 KiB
    bytes[0x0149] = 0x00; // no RAM
                          // $0100: jp $0150
    bytes[0x0100] = 0xC3;
    bytes[0x0101] = 0x50;
    bytes[0x0102] = 0x01;
    // $0150: ld a,$01 ; ldh ($FF4D),a ; stop ; ld hl,$C000 ; ld [hl],a
    bytes[0x0150] = 0x3E;
    bytes[0x0151] = 0x01;
    bytes[0x0152] = 0xE0;
    bytes[0x0153] = 0x4D;
    bytes[0x0154] = 0x10;
    bytes[0x0155] = 0x00;
    bytes[0x0156] = 0x21;
    bytes[0x0157] = 0x00;
    bytes[0x0158] = 0xC0;
    bytes[0x0159] = 0x77;
    let cart = Cartridge::load(&bytes).expect("loads");
    let mut gb = Gb::new(&cart);
    // 1000 cycles: the store is still inside the 8200-cycle STOP pause.
    gb.step(1000);
    assert_eq!(
        gb.mmu().read(0xC000),
        0,
        "the store waits for the STOP pause to end"
    );
    // One more frame: the pause is over and the store ran.
    gb.step(456 * 154);
    assert_eq!(
        gb.mmu().read(0xC000),
        1,
        "execution resumes at the instruction after STOP"
    );
    assert!(
        gb.mmu().double_speed(),
        "the armed switch made STOP toggle double speed"
    );
    assert_eq!(
        gb.mmu().read(0xFF4D) & 0x80,
        0x80,
        "$FF4D bit 7 shows the new speed"
    );
}
