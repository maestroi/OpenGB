//! Serial port ($FF01 SB / $FF02 SC), M5a: GOAL.md and Blargg's readme
//! document the protocol — each character is written to SB, then $81 to SC,
//! and the byte leaves over the link cable. Ground truth is that documented
//! protocol; `take_serial` is the pure channel the CLI drains to stdout.

use gb_core::cartridge::Cartridge;
use gb_core::mmu::Mmu;

fn mmu() -> Mmu {
    let bytes =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap();
    Mmu::new(&Cartridge::load(&bytes).unwrap())
}

#[test]
fn sb_then_sc_81_sends_the_byte() {
    let mut m = mmu();
    m.write(0xFF01, b'A'); // SB = the character
    m.write(0xFF02, 0x81); // SC bit7: start the transfer
    m.tick(4096); // internal-clock transfer takes 4096 cycles
    assert_eq!(
        m.take_serial(),
        vec![b'A'],
        "documented protocol: the SB byte leaves on $81 to SC"
    );
}

#[test]
fn sc_without_bit7_sends_nothing() {
    let mut m = mmu();
    m.write(0xFF01, b'A');
    m.write(0xFF02, 0x01); // bit7 clear: no transfer starts
    assert_eq!(m.take_serial(), Vec::<u8>::new());
    m.write(0xFF02, 0x81); // now it goes out
    m.tick(4096);
    assert_eq!(m.take_serial(), vec![b'A']);
}

#[test]
fn bytes_come_out_in_order_and_take_drains() {
    let mut m = mmu();
    for &c in b"ab" {
        m.write(0xFF01, c);
        m.write(0xFF02, 0x81);
        m.tick(4096);
    }
    assert_eq!(m.take_serial(), b"ab".to_vec());
    assert!(m.take_serial().is_empty(), "take_serial drains");
}
