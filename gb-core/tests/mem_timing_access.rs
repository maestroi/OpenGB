//! mem_timing access timing (Blargg `mem_timing`, readme: a read-only
//! instruction makes its access on the *last* cycle; a read-modify-write
//! reads next-to-last and writes last). With TAC selecting bit 7 the
//! next TIMA falling edge is at sys=$AC00 (256 cycles after boot
//! $AB00); the LD A,(nn) below starts 12 cycles before that edge, so
//! the edge falls in its last M-cycle: a last-cycle read sees the
//! incremented TIMA, an instruction-start read sees the old value.

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

fn cart_with(code: &[(u16, &[u8])]) -> Cartridge {
    let mut b = vec![0u8; 32 * 1024];
    b[0x0134..0x0134 + "MEMTIMING".len()].copy_from_slice(b"MEMTIMING");
    b[0x0147] = 0x00;
    b[0x0148] = 0x00;
    for &(addr, bytes) in code {
        b[addr as usize..addr as usize + bytes.len()].copy_from_slice(bytes);
    }
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    Cartridge::load(&b).expect("synthetic ROM-only cart loads")
}

#[test]
fn ld_a_nn_reads_tima_on_last_m_cycle() {
    // Setup ends with sys=$AB3C (see file header); 46 NOPs advance to
    // $ABF4, 12 cycles before the $AC00 falling edge.
    let mut prog: Vec<u8> = vec![
        0x3E, 0x7F, // ld a,$7F
        0xE0, 0x05, // ldh (TIMA),a
        0x3E, 0x00, // ld a,0
        0xE0, 0x06, // ldh (TMA),a
        0x3E, 0x07, // ld a,$07 (enable, select 11: bit 7)
        0xE0, 0x07, // ldh (TAC),a
    ];
    prog.resize(prog.len() + 46, 0x00); // nop x46: sys $AB3C -> $ABF4
    prog.extend_from_slice(&[
        0xFA, 0x05, 0xFF, // ld a,($FF05) TIMA
        0x18, 0xFE, // jr -2 (spin, preserving A)
    ]);
    let mut g = Gb::new(&cart_with(&[(0x0100, &prog)]));
    g.step(2000);
    assert_eq!(
        g.cpu().a,
        0x80,
        "TIMA read on the last M-cycle sees the increment at $AC00"
    );
}
