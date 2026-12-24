//! M4b ground truth: the APU's NR52 channel-status bits and the length
//! counter (Pan Docs "Audio Registers" NR52/NR1x, "Audio_details": length
//! clock 256 Hz = one tick per 16384 CPU cycles, doubled in double speed).
//! A NRx1/NRx4 bit-7 trigger with the DAC on (NRx2 & $F8 != 0) and length
//! enabled (NRx4 bit 6) sets the channel's NR52 active bit; the length
//! counter (64 - NRx1 bits 5-0) then expires after that many length clocks
//! and clears it. NR11=$FF → length 1 → CH1 active for exactly one length
//! clock. Expected values are the documented semantics, not this build's
//! output.

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

/// CGB ROM that triggers CH1 (NR14=$C0, NR11=$FF, NR12=$08, NR14=$C0) at
/// $0150 and then spins.
fn ch1_rom() -> Vec<u8> {
    let mut bytes = vec![0u8; 0x4000];
    bytes[0x0143] = 0x80; // colour cartridge
    bytes[0x0147] = 0x00; // ROM ONLY
    bytes[0x0148] = 0x00; // 32 KiB
    bytes[0x0149] = 0x00; // no RAM
                          // $0100: jp $0150
    bytes[0x0100] = 0xC3;
    bytes[0x0101] = 0x50;
    bytes[0x0102] = 0x01;
    // $0150: ld a,$C0 ; ldh ($14),a ; ld a,$FF ; ldh ($11),a ;
    //        ld a,$08 ; ldh ($12),a ; ld a,$C0 ; ldh ($14),a ; jr $0150
    let code = [
        0x3E, 0xC0, 0xE0, 0x14, 0x3E, 0xFF, 0xE0, 0x11, 0x3E, 0x08, 0xE0, 0x12, 0x3E, 0xC0, 0xE0,
        0x14, 0x18, 0xFE,
    ];
    bytes[0x0150..0x0150 + code.len()].copy_from_slice(&code);
    bytes
}

#[test]
fn nr52_bit0_tracks_ch1_length_at_normal_speed() {
    let cart = Cartridge::load(&ch1_rom()).expect("loads");
    let mut gb = Gb::new(&cart);
    gb.step(100);
    assert_eq!(
        gb.mmu().read(0xFF26) & 1,
        1,
        "the CH1 trigger (DAC on, length enabled) sets NR52 bit 0"
    );
    // One length clock is 16384 CPU cycles (256 Hz); length 1 expires.
    gb.step(17000);
    assert_eq!(
        gb.mmu().read(0xFF26) & 1,
        0,
        "the length counter expiry clears NR52 bit 0"
    );
}

#[test]
fn nr52_length_clock_doubles_in_double_speed() {
    let mut bytes = ch1_rom();
    // $0150: arm KEY1, STOP, then the CH1 trigger, then spin.
    let pre = [0x3E, 0x01, 0xE0, 0x4D, 0x10, 0x00];
    let code = [
        0x3E, 0xC0, 0xE0, 0x14, 0x3E, 0xFF, 0xE0, 0x11, 0x3E, 0x08, 0xE0, 0x12, 0x3E, 0xC0, 0xE0,
        0x14, 0x18, 0xFE,
    ];
    bytes[0x0150..0x0150 + pre.len()].copy_from_slice(&pre);
    bytes[0x0156..0x0156 + code.len()].copy_from_slice(&code);
    let cart = Cartridge::load(&bytes).expect("loads");
    let mut gb = Gb::new(&cart);
    // Past the 8200-cycle STOP pause the trigger has run.
    gb.step(9000);
    assert_eq!(
        gb.mmu().read(0xFF26) & 1,
        1,
        "CH1 is triggered after the STOP pause"
    );
    // In double speed the length clock runs at half the CPU rate: 20000
    // cycles are still inside one 32768-cycle period.
    gb.step(20000);
    assert_eq!(
        gb.mmu().read(0xFF26) & 1,
        1,
        "the length clock is halved in double speed (20000 < 32768)"
    );
    gb.step(20000);
    assert_eq!(
        gb.mmu().read(0xFF26) & 1,
        0,
        "40000 cycles past the trigger expire the length-1 counter"
    );
}
