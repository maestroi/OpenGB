//! Serial transfer timing ($FF01 SB / $FF02 SC): internal-clock transfer
//! completes after 4096 cycles, external-clock never auto-completes,
//! clearing SC bit 7 cancels. Pan Docs "Serial Communication": internal
//! clock takes 4096 cycles (1 bit per 512 cycles).

use gb_core::cartridge::Cartridge;
use gb_core::mmu::Mmu;

fn mmu() -> Mmu {
    let bytes =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap();
    let mut m = Mmu::new(&Cartridge::load(&bytes).unwrap());
    m.write(0xFF0F, 0x00); // clear IF
    m
}

#[test]
fn internal_transfer_completes_after_4096_cycles() {
    let mut m = mmu();
    m.write(0xFF01, b'A');
    m.write(0xFF02, 0x81);
    assert!(m.take_serial().is_empty());
    assert_eq!(m.io_get(0x0F) & 0x08, 0);
    assert_eq!(m.io_get(0x02) & 0x80, 0x80);
    m.tick(4095);
    assert!(m.take_serial().is_empty());
    assert_eq!(m.io_get(0x0F) & 0x08, 0);
    assert_eq!(m.io_get(0x02) & 0x80, 0x80);
    m.tick(1);
    assert_eq!(m.take_serial(), vec![b'A']);
    assert_eq!(m.io_get(0x0F) & 0x08, 0x08);
    assert_eq!(m.io_get(0x02) & 0x80, 0);
}

#[test]
fn external_transfer_never_completes_alone() {
    let mut m = mmu();
    m.write(0xFF01, b'A');
    m.write(0xFF02, 0x80);
    m.tick(100_000);
    assert!(m.take_serial().is_empty());
    assert_eq!(m.io_get(0x0F) & 0x08, 0);
    assert_eq!(m.io_get(0x02) & 0x80, 0x80);
}

#[test]
fn clearing_sc_bit7_cancels_pending_transfer() {
    let mut m = mmu();
    m.write(0xFF01, b'A');
    m.write(0xFF02, 0x81);
    m.tick(100);
    m.write(0xFF02, 0x01);
    m.tick(10_000);
    assert!(m.take_serial().is_empty());
    assert_eq!(m.io_get(0x0F) & 0x08, 0);
}

#[test]
fn cancelling_then_rearming_restarts_transfer() {
    let mut m = mmu();
    m.write(0xFF01, b'A');
    m.write(0xFF02, 0x81);
    m.tick(4000);
    m.write(0xFF02, 0x01);
    m.write(0xFF01, b'B');
    m.write(0xFF02, 0x81);
    m.tick(96);
    assert!(m.take_serial().is_empty());
    m.tick(3999);
    assert!(m.take_serial().is_empty());
    m.tick(1);
    assert_eq!(m.take_serial(), vec![b'B']);
    assert_eq!(m.io_get(0x0F) & 0x08, 0x08);
}

#[test]
fn sc_write_with_bit7_set_does_not_restart_in_flight_transfer() {
    let mut m = mmu();
    m.write(0xFF01, b'A');
    m.write(0xFF02, 0x83);
    m.tick(4000);
    m.write(0xFF02, 0x83);
    m.tick(96);
    assert_eq!(m.take_serial(), vec![b'A']);
    assert_eq!(m.io_get(0x0F) & 0x08, 0x08);
}

#[test]
fn successive_internal_transfers_stay_in_order() {
    let mut m = mmu();
    m.write(0xFF01, b'a');
    m.write(0xFF02, 0x81);
    m.tick(4096);
    m.write(0xFF01, b'b');
    m.write(0xFF02, 0x81);
    m.tick(4096);
    assert_eq!(m.take_serial(), b"ab".to_vec());
}
