//! PPU line-renderer behaviour tests (M3b), against documented hardware
//! semantics (Pan Docs + the dmg-acid2 README), never this program's output:
//!
//! * `line_is_rendered_after_its_cpu_writes`: dmg-acid2 writes per-row
//!   registers through LY=LYC interrupts ("The test uses LY=LYC coincidence
//!   interrupts to perform register writes on specific rows"); a line-based
//!   renderer must therefore render each line with the state its own scanline
//!   left behind, not the state at its beginning. The ROM below arms a LYC=$08
//!   interrupt whose handler clears LCDC bit 0 — rows 0–7 keep the background,
//!   row 8 must be blank.
//! * `obj_y_flip_mirrors_8x16`: an 8×16 object with OAM bit 6 (Y flip) shows
//!   its bottom tile on top (Pan Docs, OAM byte 3).

use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};

/// Minimal 32KB ROM-ONLY image with `code` at $0100 and a valid header.
fn synth_rom(code: &[u8]) -> Cartridge {
    let mut rom = vec![0u8; 0x8000];
    rom[0x147] = 0x00; // ROM ONLY
    rom[0x148] = 0x00; // 32KB
    rom[0x149] = 0x00; // no RAM
    rom[0x100..0x100 + code.len()].copy_from_slice(code);
    let mut x = 0u8;
    for &b in &rom[0x134..0x14D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    rom[0x14D] = x;
    Cartridge::load(&rom).expect("valid synthetic cart")
}

#[test]
fn line_is_rendered_after_its_cpu_writes() {
    // $0048 handler: LD A,$00; LDH ($FF40),A (LCDC=0 → BG off); JR itself.
    // $0100: LD A,$40; LDH ($FF41),A (STAT bit 6: LYC int select);
    //        LD A,$08; LDH ($FF45),A (LYC=$08);
    //        LD A,$02; LD ($FF00+C),A via EA FF FF (IE=STAT);
    //        EI; HALT; JR self.
    let mut rom = vec![0u8; 0x8000];
    rom[0x0048..0x004E].copy_from_slice(&[0x3E, 0x00, 0xE0, 0x40, 0x18, 0xFE]);
    rom[0x0100..0x010F].copy_from_slice(&[
        0x3E, 0x40, 0xE0, 0x41, 0x3E, 0x08, 0xE0, 0x45, 0x3E, 0x02, 0xEA, 0xFF, 0xFF, 0xFB, 0x76,
    ]);
    let mut x = 0u8;
    for &b in &rom[0x134..0x14D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    rom[0x14D] = x;
    let cart = Cartridge::load(&rom).unwrap();
    let mut gb = Gb::new(&cart);
    // BG: tile 0 = solid colour 1 (unsigned $8000), map $9800 all tile 0,
    // BGP identity. Cold Gb starts with LCDC=0, so set it explicitly.
    let m = gb.mmu_mut();
    for r in 0..8u16 {
        m.write(0x8000 + r * 2, 0xFF); // lo: all colour-1 bits
        m.write(0x8000 + r * 2 + 1, 0x00);
    }
    for i in 0..0x400 {
        m.write(0x9800 + i, 0);
    }
    m.write(0xFF47, 0xE4); // BGP identity
    m.write(0xFF40, 0x91); // LCD on, BG on, map $9800, unsigned tiles
                           // m is a borrow; nothing to drop
                           // 10 scanlines: rows 0–7 rendered with BG on, row 8 after the handler.
    gb.step(CYCLES_PER_FRAME / 154 * 10);
    let fb = gb.frame_buffer();
    for y in 0..8u8 {
        assert_eq!(fb[y as usize * 160], 1, "row {y}: BG must show");
    }
    assert_eq!(fb[8 * 160], 0, "row 8: LCDC.0=0 written by the LYC handler");
}

#[test]
fn obj_y_flip_mirrors_8x16() {
    // Tile $0C = solid colour 1, tile $0D = solid colour 2 (unsigned $8000).
    // One 8×16 object at screen rows 8–15, X=8, tile $0C, Y flip (bit 6).
    // LCDC: LCD on, OBJ on, 8×16, BG off → $86. OBP0=$E4 (identity).
    let mut gb = Gb::new(&synth_rom(&[0x00]));
    let m = gb.mmu_mut();
    for r in 0..8u16 {
        m.write(0x8000 + 0x0C * 16 + r * 2, 0xFF); // colour 1
        m.write(0x8000 + 0x0C * 16 + r * 2 + 1, 0x00);
        m.write(0x8000 + 0x0D * 16 + r * 2, 0x00); // colour 2
        m.write(0x8000 + 0x0D * 16 + r * 2 + 1, 0xFF);
    }
    m.write(0xFE00, 24); // Y=24 → top row 8
    m.write(0xFE01, 8); // X=8 → screen col 0
    m.write(0xFE02, 0x0C);
    m.write(0xFE03, 0x40); // Y flip
    m.write(0xFF40, 0x86); // LCD on, OBJ on, 8×16, BG off
    m.write(0xFF48, 0xE4); // OBP0 identity (0xFC would map every colour to 3)
                           // m is a borrow; nothing to drop
    gb.step(CYCLES_PER_FRAME); // full frame: rows 0–15
    let fb = gb.frame_buffer();
    // Y-flip mirrors the 16 object rows: screen row 8 shows object row 15
    // (tile $0D → colour 2 → shade 2; unflipped would show $0C → shade 1),
    // and screen row 16 shows object row 7 (tile $0C → shade 1; unflipped
    // would show $0D → shade 2). Both rows discriminate flip vs no flip.
    assert_eq!(fb[8 * 160], 2, "row 8 must show the flipped (bottom) tile");
    assert_eq!(fb[16 * 160], 1, "row 16 must show the flipped (top) tile");
}

#[test]
fn stat_reports_hblank_mode_during_a_visible_line() {
    // Boxxle waits with `LDH A,(STAT); AND 3; JR NZ` until mode 0. A renderer
    // that leaves STAT in mode 3 for the whole line never leaves that loop.
    let cart = synth_rom(&[0x18, 0xFE]); // JR self
    let mut gb = Gb::new(&cart);
    let mut saw_hblank = false;
    let mut saw_oam = false;
    for _ in 0..456 {
        gb.step(1);
        let mode = gb.mmu().read(0xFF41) & 3;
        if mode == 0 && gb.mmu().read(0xFF44) < 144 {
            saw_hblank = true;
        }
        if mode == 2 {
            saw_oam = true;
        }
    }
    assert!(saw_oam, "a visible line must enter mode 2");
    assert!(saw_hblank, "a visible line must enter mode 0");
}

#[test]
fn reti_pops_pushed_pc_and_resumes_main() {
    // Interrupt service pushes PC then F; RETI must pop both (flags first,
    // they sit below the PC) and resume the instruction after the HALT.
    // Handler $0048: LD A,$5A; LD HL,$C000; LD (HL),A; RETI.
    // Main $0100: arm LYC=$08 STAT int, EI, HALT; then LD A,$A5;
    // LD HL,$C001; LD (HL),A; JR self.
    let mut rom = vec![0u8; 0x8000];
    rom[0x0048..0x004F].copy_from_slice(&[0x3E, 0x5A, 0x21, 0x00, 0xC0, 0x77, 0xD9]);
    rom[0x0100..0x0117].copy_from_slice(&[
        0x3E, 0x40, 0xE0, 0x41, 0x3E, 0x08, 0xE0, 0x45, 0x3E, 0x02, 0xEA, 0xFF, 0xFF, 0xFB, 0x76,
        0x3E, 0xA5, 0x21, 0x01, 0xC0, 0x77, 0x18, 0xFE,
    ]);
    let mut x = 0u8;
    for &b in &rom[0x134..0x14D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    rom[0x14D] = x;
    let cart = Cartridge::load(&rom).unwrap();
    let mut gb = Gb::new(&cart);
    gb.step(CYCLES_PER_FRAME / 154 * 12); // rows 0–11: int fires at LY=8
    let m = gb.mmu();
    assert_eq!(m.read(0xC000), 0x5A, "handler must run and write $5A");
    assert_eq!(m.read(0xC001), 0xA5, "RETI must resume main after the HALT");
}

#[test]
fn window_at_wy_zero_covers_the_first_line() {
    // Pan Docs: the window is drawn from WY, including WY=0. Pokemon Red
    // puts its NEW GAME menu on the window with WY=0; a latch that resets
    // at LY=0 and never compares WY=0 leaves that menu invisible.
    let mut gb = Gb::new(&synth_rom(&[0x18, 0xFE]));
    let m = gb.mmu_mut();
    // Signed tile 1 at $9010, solid colour 3. Background tile 0 stays blank.
    for r in 0..8u16 {
        m.write(0x9010 + r * 2, 0xFF);
        m.write(0x9010 + r * 2 + 1, 0xFF);
    }
    for i in 0..32 * 32u16 {
        m.write(0x9C00 + i, 1);
        m.write(0x9800 + i, 0);
    }
    m.write(0xFF47, 0xE4); // BGP identity
    m.write(0xFF4A, 0); // WY
    m.write(0xFF4B, 7); // WX: window starts at x=0
    m.write(0xFF40, 0xE1); // LCD on, BG on, window on, window map $9C00, signed tiles
    gb.step(CYCLES_PER_FRAME * 2);
    let fb = gb.frame_buffer();
    assert_eq!(fb[0], 3, "WY=0 must draw the window on line 0");
    assert_eq!(
        fb[143 * 160 + 159],
        3,
        "WY=0 window must cover the last line"
    );
}
