//! MBC3 banking without a clock (Pan Docs "MBC3", GOAL.md "Facts"):
//! 7-bit ROM bank at $2000–$3FFF (writing 0 selects 1), RAM enable at
//! $0000–$1FFF, $4000–$5FFF picks RAM bank $00–$07 or clock register
//! $08–$0C at $A000–$BFFF, $00 then $01 to $6000–$7FFF latches the
//! clock. Clock registers hold what was written and never tick.
//!
//! Synthetic cart: 2 MiB ROM (code $06, 128 banks) where bank N's first
//! byte is N, 32 KiB RAM (code $03, four 8 KiB banks), type $13.

use gb_core::cartridge::Cartridge;
use gb_core::mmu::Mmu;

fn mbc3_cart() -> Cartridge {
    let mut b = vec![0u8; 2 * 1024 * 1024];
    for bank in 0..128usize {
        b[bank * 0x4000] = bank as u8;
    }
    b[0x0134..0x0134 + "TESTCART".len()].copy_from_slice(b"TESTCART");
    b[0x0147] = 0x13; // MBC3+RAM+BATTERY
    b[0x0148] = 0x06; // 2 MiB ROM
    b[0x0149] = 0x03; // 32 KiB RAM
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    Cartridge::load(&b).expect("synthetic MBC3 cart loads")
}

/// Read the marker byte of the ROM bank mapped at $4000–$7FFF.
fn mapped_bank(mmu: &Mmu) -> u8 {
    mmu.read(0x4000)
}

#[test]
fn rom_bank_7bit_and_writing_zero_selects_bank_one() {
    let mut mmu = Mmu::new(&mbc3_cart());
    assert_eq!(mapped_bank(&mmu), 1, "power-on bank is 1");
    mmu.write(0x2000, 0x00);
    assert_eq!(mapped_bank(&mmu), 1, "writing 0 selects bank 1");
    mmu.write(0x2000, 0x20);
    assert_eq!(mapped_bank(&mmu), 0x20, "bank $20 is supported on MBC3");
    mmu.write(0x3FFF, 0x7F);
    assert_eq!(mapped_bank(&mmu), 0x7F, "top of the 7-bit range");
    mmu.write(0x2000, 0x05);
    assert_eq!(mapped_bank(&mmu), 0x05);
    assert_eq!(mmu.read(0x0000), 0, "$0000–$3FFF stays bank 0");
}

#[test]
fn rom_bank_written_value_is_masked_to_seven_bits() {
    let mut mmu = Mmu::new(&mbc3_cart());
    mmu.write(0x2000, 0xFF);
    assert_eq!(mapped_bank(&mmu), 0x7F);
    mmu.write(0x2000, 0x80);
    assert_eq!(mapped_bank(&mmu), 1, "$80 & $7F == 0 selects bank 1");
}

#[test]
fn ram_enable_gates_ram_access() {
    let mut mmu = Mmu::new(&mbc3_cart());
    mmu.write(0xA000, 0x42);
    assert_eq!(mmu.read(0xA000), 0xFF, "RAM disabled reads open bus");
    mmu.write(0x0000, 0x0A);
    assert_eq!(mmu.read(0xA000), 0xFF, "write while disabled was ignored");
    mmu.write(0xA000, 0x42);
    assert_eq!(mmu.read(0xA000), 0x42);
    mmu.write(0x1FFF, 0x00);
    assert_eq!(mmu.read(0xA000), 0xFF, "disabling blocks reads again");
}

#[test]
fn ram_banks_are_independent() {
    let mut mmu = Mmu::new(&mbc3_cart());
    mmu.write(0x0000, 0x0A);
    mmu.write(0x4000, 0x00);
    mmu.write(0xA000, 0x11);
    mmu.write(0x4000, 0x03);
    assert_eq!(mmu.read(0xA000), 0xFF, "bank 3 starts untouched");
    mmu.write(0xA000, 0x33);
    mmu.write(0x4000, 0x00);
    assert_eq!(mmu.read(0xA000), 0x11, "bank 0 keeps its byte");
    mmu.write(0x4000, 0x03);
    assert_eq!(mmu.read(0xA000), 0x33, "bank 3 keeps its own byte");
}

#[test]
fn clock_registers_hold_written_values_only_after_latch_and_never_tick() {
    let mut mmu = Mmu::new(&mbc3_cart());
    mmu.write(0x0000, 0x0A);
    mmu.write(0x4000, 0x08); // RTC seconds
    mmu.write(0xA000, 0x2A);
    assert_eq!(mmu.read(0xA000), 0, "unlatched write is not readable yet");
    mmu.write(0x6000, 0x00);
    mmu.write(0x6000, 0x01); // latch
    assert_eq!(mmu.read(0xA000), 0x2A, "latched value is readable");
    mmu.write(0x4000, 0x09); // RTC minutes
    mmu.write(0xA000, 0x1B);
    mmu.write(0x6000, 0x00);
    mmu.write(0x6000, 0x01);
    assert_eq!(mmu.read(0xA000), 0x1B);
    mmu.write(0x4000, 0x08);
    assert_eq!(mmu.read(0xA000), 0x2A, "seconds register unchanged");
    mmu.tick(1_000_000); // no clock: time passing must not change it
    assert_eq!(mmu.read(0xA000), 0x2A, "clock registers never tick");
}

#[test]
fn latch_requires_zero_then_one_and_ram_enable() {
    let mut mmu = Mmu::new(&mbc3_cart());
    // Writes while RAM/Timer is disabled do not reach the clock.
    mmu.write(0x4000, 0x08);
    mmu.write(0xA000, 0x55);
    mmu.write(0x6000, 0x00);
    mmu.write(0x6000, 0x01);
    mmu.write(0x0000, 0x0A);
    assert_eq!(mmu.read(0xA000), 0x00, "disabled write was ignored");
    // A lone $01 does not latch.
    mmu.write(0xA000, 0x33);
    mmu.write(0x6000, 0x01);
    assert_eq!(mmu.read(0xA000), 0x00, "$01 alone must not latch");
    // $01 then $00 does not latch either.
    mmu.write(0x6000, 0x01);
    mmu.write(0x6000, 0x00);
    assert_eq!(mmu.read(0xA000), 0x00, "$01 then $00 must not latch");
    mmu.write(0x6000, 0x01);
    assert_eq!(mmu.read(0xA000), 0x33, "$00 then $01 latches");
}

#[test]
fn clock_register_selection_does_not_touch_ram() {
    let mut mmu = Mmu::new(&mbc3_cart());
    mmu.write(0x0000, 0x0A);
    mmu.write(0x4000, 0x00);
    mmu.write(0xA000, 0x42);
    mmu.write(0x4000, 0x0C); // RTC DH
    mmu.write(0xA000, 0x77);
    mmu.write(0x6000, 0x00);
    mmu.write(0x6000, 0x01);
    assert_eq!(mmu.read(0xA000), 0x77);
    mmu.write(0x4000, 0x00);
    assert_eq!(mmu.read(0xA000), 0x42, "RAM bank 0 untouched by RTC write");
}

#[test]
fn select_above_0c_maps_nothing() {
    let mut mmu = Mmu::new(&mbc3_cart());
    mmu.write(0x0000, 0x0A);
    mmu.write(0x4000, 0x0D);
    assert_eq!(mmu.read(0xA000), 0xFF, "$0D is neither RAM bank nor RTC");
    mmu.write(0xA000, 0x42);
    mmu.write(0x4000, 0x00);
    assert_eq!(mmu.read(0xA000), 0xFF, "write to $0D was ignored");
}
