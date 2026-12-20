//! M8a regression: Libbet must boot past its VBlank/STAT halt and draw its
//! title screen instead of sitting on a white screen forever.
//!
//! Root cause this pins: the STAT interrupt-select bits live in bits 6..3
//! (Pan Docs FF41: 6=LYC, 5=mode2, 4=mode1, 3=mode0). The PPU recomputed STAT
//! each line with a `0b1111_0000` mask, which cleared bit 3 (mode 0 / HBlank
//! select). Libbet enables exactly that select (`STAT=$08`) and then HALTs
//! waiting for the STAT interrupt, so with bit 3 wiped the awaited interrupt
//! never raised IF bit 1 and the CPU halted forever on a blank screen.
use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};

fn run_libbet(frames: u32) -> Gb {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms/libbet.gb");
    let bytes = std::fs::read(&path).expect("read rom");
    let cart = Cartridge::load(&bytes).expect("load");
    let mut gb = Gb::new(&cart);
    for _ in 0..frames {
        for _ in 0..CYCLES_PER_FRAME / 456 {
            gb.step(456);
        }
    }
    gb
}

/// True when the framebuffer shows more than one shade (i.e. something was
/// drawn). A blank screen is a single uniform shade.
fn distinct_shades(fb: &[u8]) -> usize {
    let mut seen = [false; 4];
    for &s in fb {
        seen[s as usize] = true;
    }
    seen.iter().filter(|&&b| b).count()
}

#[test]
fn libbet_draws_title_screen() {
    // Boot delay is ~30 VBlanks, then the halt; give the title time to appear.
    let gb = run_libbet(300);
    let fb = gb.frame_buffer();
    assert_eq!(fb.len(), 160 * 144);
    let distinct = distinct_shades(fb);
    assert!(
        distinct >= 2,
        "framebuffer is uniform ({distinct} shade): Libbet never left its halt — \
         title screen not drawn"
    );
}
