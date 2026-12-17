//! Joypad $FF00 (M4) against Pan Docs "Joypad Input": the lower nibble is
//! read-only; a write selects which group reads out (bit 5 = buttons SsBA,
//! bit 4 = d-pad), a pressed button reads as 0. Ground truth is the page's
//! bit table: bit3 = Start/Down, bit2 = Select/Up, bit1 = B/Left, bit0 = A/Right.

use gb_core::cartridge::Cartridge;
use gb_core::mmu::{
    Mmu, BTN_A, BTN_B, BTN_DOWN, BTN_LEFT, BTN_RIGHT, BTN_SELECT, BTN_START, BTN_UP,
};

fn mmu() -> Mmu {
    let bytes =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap();
    Mmu::new(&Cartridge::load(&bytes).unwrap())
}

#[test]
fn neither_group_selected_reads_all_released() {
    let mut m = mmu();
    m.write(0xFF00, 0x30); // both select bits 1
    assert_eq!(
        m.read(0xFF00),
        0x3F,
        "Pan Docs: $30 written → low nibble reads $F"
    );
}

#[test]
fn pressed_button_reads_as_zero_bit() {
    let mut m = mmu();
    m.write(0xFF00, 0x10); // bit5=0 → buttons selected (SsBA)
    m.set_buttons(BTN_A);
    // bit0 = A pressed → 0; rest 1 → nibble $E; select bits stay readable.
    assert_eq!(m.read(0xFF00), 0x1E);
}

#[test]
fn button_group_start_and_b() {
    let mut m = mmu();
    m.write(0xFF00, 0x10); // select buttons
    m.set_buttons(BTN_START | BTN_B);
    // bit3 = Start, bit1 = B → 0; nibble $5.
    assert_eq!(m.read(0xFF00) & 0x0F, 0x05);
}

#[test]
fn dpad_group_down_and_right() {
    let mut m = mmu();
    m.write(0xFF00, 0x20); // bit4=0 → d-pad selected
    m.set_buttons(BTN_DOWN | BTN_RIGHT);
    // bit3 = Down, bit0 = Right → 0; nibble $6.
    assert_eq!(m.read(0xFF00) & 0x0F, 0x06);
}

#[test]
fn dpad_group_select_bit_does_not_leak_buttons() {
    let mut m = mmu();
    m.write(0xFF00, 0x20); // d-pad selected only
    m.set_buttons(BTN_A | BTN_START); // button bits pressed
                                      // Button group not selected → its presses must not touch the nibble.
    assert_eq!(m.read(0xFF00) & 0x0F, 0x0F);
    let _ = (BTN_B, BTN_LEFT, BTN_UP, BTN_SELECT); // constants exist for the key map
}
