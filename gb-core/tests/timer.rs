//! Timer / divider (Pan Docs "Timer and Divider Registers" and "Timer
//! Obscure Behaviour"): DIV is the high byte of a 16-bit system counter;
//! TIMA increments on the *falling* edge of the TAC-selected counter bit
//! (and only while TAC is enabled). Resetting DIV or changing TAC can
//! itself create a falling edge. On overflow TIMA reads $00 for one
//! M-cycle before TMA is copied and IF bit 2 is set.

use gb_core::cartridge::Cartridge;
use gb_core::mmu::Mmu;

fn rom_only_cart() -> Cartridge {
    let mut b = vec![0u8; 32 * 1024];
    b[0x0134..0x0134 + "TIMERTEST".len()].copy_from_slice(b"TIMERTEST");
    b[0x0147] = 0x00; // ROM ONLY
    b[0x0148] = 0x00; // 32 KiB
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    Cartridge::load(&b).expect("synthetic ROM-only cart loads")
}

fn mmu() -> Mmu {
    Mmu::new(&rom_only_cart())
}

/// Boot phase: DIV=$AB means the counter starts at $AB00. Select 11 watches
/// bit 7, which is 0 at $AB00, rises at $AB80 (+128) and falls at $AC00
/// (+256) — the falling edge, not the rise, increments TIMA.
#[test]
fn boot_phase_uses_selected_bit_of_ab00_counter() {
    let mut m = mmu();
    assert_eq!(m.read(0xFF04), 0xAB, "post-boot DIV is $AB");
    m.write(0xFF05, 0x00);
    m.write(0xFF07, 0x07); // enable, select 11 (bit 7)
    m.tick(255);
    assert_eq!(
        m.read(0xFF05),
        0x00,
        "bit 7 rose at +128 but has not fallen"
    );
    m.tick(1);
    assert_eq!(m.read(0xFF05), 0x01, "bit 7 falls at $AC00");
    m.tick(256);
    assert_eq!(m.read(0xFF05), 0x02, "one more full period");
}

/// Writing DIV resets the counter to 0; if the selected bit was 1, that
/// reset is a falling edge and TIMA increments at once.
#[test]
fn div_write_with_selected_bit_set_ticks_tima() {
    let mut m = mmu();
    m.write(0xFF07, 0x04); // enable, select 00 (bit 9)
    m.write(0xFF04, 0x00); // reset counter
    m.write(0xFF05, 0x10);
    m.tick(512); // bit 9 rises at 512, no falling edge yet
    assert_eq!(m.read(0xFF05), 0x10);
    m.write(0xFF04, 0x00); // reset while bit 9 is 1
    m.tick(0); // apply the queued DIV write
    assert_eq!(m.read(0xFF05), 0x11, "DIV reset is a falling edge");
    assert_eq!(m.read(0xFF04), 0x00, "DIV reads $00 after a write");
    m.write(0xFF04, 0x00); // bit 9 is 0 now: no second tick
    m.tick(0);
    assert_eq!(m.read(0xFF05), 0x11);
}

/// Changing the TAC clock select from a set bit to an unset bit, or
/// disabling the timer while its bit is set, is a falling edge.
#[test]
fn tac_select_change_and_disable_tick_when_bit_set() {
    let mut m = mmu();
    m.write(0xFF07, 0x04); // select 00 (bit 9)
    m.write(0xFF04, 0x00); // reset (boot counter's bit 9 was set: may tick)
    m.write(0xFF05, 0x20);
    m.tick(512); // bit 9 rises at 512, no falling edge yet
    assert_eq!(m.read(0xFF05), 0x20);
    m.write(0xFF07, 0x05); // select 01: bit 3 is 0 at sys=512
    m.tick(0); // apply the queued TAC write
    assert_eq!(m.read(0xFF05), 0x21, "select 1->0 ticks");
    m.write(0xFF04, 0x00); // reset; select 01 bit 3 is 0
    m.tick(8); // bit 3 rises
    m.write(0xFF07, 0x00); // disable while bit 3 is 1
    m.tick(0);
    assert_eq!(m.read(0xFF05), 0x22, "disabling with bit set ticks");
}

/// Overflow: TIMA reads $00 while the reload is pending, then TMA is
/// copied. Select 10 watches bit 5: first falling edge at sys=64
/// after a DIV reset. The copy lands 5 ticks after the overflow tick
/// and IF is requested one tick before the copy (the Mooneye
/// `tima_reload` / `*_write_reloading` / `rapid_toggle` probes pin
/// exactly this boundary, with timer accesses now deferred to their
/// M-cycle).
#[test]
fn overflow_reloads_tma_one_m_cycle_late() {
    let mut m = mmu();
    m.write(0xFF06, 0x23); // TMA
    m.write(0xFF05, 0xFF); // TIMA
    m.write(0xFF07, 0x06); // enable, select 10 (bit 5)
    m.write(0xFF04, 0x00);
    m.tick(60);
    assert_eq!(m.read(0xFF05), 0xFF, "no falling edge yet");
    m.tick(4); // falling edge at sys=64: overflow
    assert_eq!(m.read(0xFF05), 0x00, "TIMA is $00 during the reload delay");
    m.tick(3); // still in the delay window
    assert_eq!(m.read(0xFF05), 0x00, "TIMA still $00");
    assert_eq!(m.read(0xFF0F) & 0x04, 0, "IF not set yet");
    m.tick(1); // 4th tick: IF requested, copy still pending
    assert_eq!(m.read(0xFF05), 0x00, "TMA copy not landed yet");
    assert_ne!(m.read(0xFF0F) & 0x04, 0, "IF bit 2 set one tick early");
    m.tick(1); // the copy lands, 5 ticks after the overflow
    assert_eq!(m.read(0xFF05), 0x23, "TMA copied after the delay");
}

/// Writing TIMA during the reload M-cycle is overwritten by the pending
/// reload, and a TMA write in that window is the value copied.
#[test]
fn writes_during_reload_window_are_overwritten_by_reload() {
    let mut m = mmu();
    m.write(0xFF06, 0x23);
    m.write(0xFF05, 0xFF);
    m.write(0xFF07, 0x06);
    m.write(0xFF04, 0x00);
    m.tick(64); // overflow, reload pending
    assert_eq!(m.read(0xFF05), 0x00);
    m.tick(1); // one cycle into cycle B (a write now is not cycle A)
    m.write(0xFF05, 0x55); // during cycle B
    m.write(0xFF06, 0x42); // during cycle B: copied value
    m.tick(4);
    assert_eq!(
        m.read(0xFF05),
        0x42,
        "reload overwrites TIMA, using new TMA"
    );
    assert_ne!(m.read(0xFF0F) & 0x04, 0);
}

/// Writing TIMA in the overflow's own cycle (before any further tick)
/// cancels the overflow: the written value stays and IF is not set.
#[test]
fn tima_write_in_overflow_cycle_cancels_reload() {
    let mut m = mmu();
    m.write(0xFF06, 0x23);
    m.write(0xFF05, 0xFF);
    m.write(0xFF07, 0x06);
    m.write(0xFF04, 0x00);
    m.tick(64); // overflow: TIMA $00, reload pending
    assert_eq!(m.read(0xFF05), 0x00);
    m.write(0xFF05, 0x55); // cycle A
    m.tick(16);
    assert_eq!(m.read(0xFF05), 0x55, "written value stays, no reload");
    assert_eq!(m.read(0xFF0F) & 0x04, 0, "no interrupt request");
}
