//! Terminal renderer (M4): the 160×144 framebuffer drawn as half-block text.
//!
//! Ground truth 1 — the reference picture: `openloop look` decodes a terminal
//! capture as ▀ = top pixel lit, ▄ = bottom lit, █ = both, any other character
//! unlit (its ttyFrame), and checks/m4.sh demands every one of the 160×144
//! pixels agree lit/unlit with reference-dmg.png's non-background pixels. This
//! test applies the same decode to our characters against that PNG (read back
//! with the png decoder, independent of anything opengb writes).
//! Ground truth 2 — the documented encoding on a synthetic frame: two Game Boy
//! rows per terminal row, white rows unlit (a space).

use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};
use opengb::term;

fn acid2_cart() -> Cartridge {
    Cartridge::load(
        &std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap(),
    )
    .unwrap()
}

fn reference() -> Option<Vec<u8>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../test-roms/reference-dmg.png"
    );
    let file = std::fs::File::open(path).ok()?;
    let mut reader = png::Decoder::new(file).read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    // dmg-acid2's reference is a 2-bit grayscale PNG: unpack to 2-bit indices.
    assert_eq!(
        (info.width, info.height, info.color_type, info.bit_depth),
        (160, 144, png::ColorType::Grayscale, png::BitDepth::Two)
    );
    let mut px = Vec::with_capacity(160 * 144);
    for &b in &buf {
        px.push((b >> 6) & 3);
        px.push((b >> 4) & 3);
        px.push((b >> 2) & 3);
        px.push(b & 3);
    }
    Some(px)
}

#[test]
fn half_blocks_reproduce_the_reference_picture() {
    let Some(px) = reference() else {
        eprintln!("skipping: test-roms/reference-dmg.png absent");
        return;
    };
    // Background = most common colour, the rule openloop look uses.
    let mut counts = [0usize; 256];
    for &p in &px {
        counts[p as usize] += 1;
    }
    let bg = counts.iter().enumerate().max_by_key(|&(_, n)| n).unwrap().0 as u8;

    let mut gb = Gb::new(&acid2_cart());
    for _ in 0..600 {
        gb.step(CYCLES_PER_FRAME);
    }
    let chars = term::half_block_chars(gb.frame_buffer());
    assert_eq!(chars.len(), 72 * 160);
    let mut mismatch = 0;
    for y in 0..72 {
        for x in 0..160 {
            let c = chars[y * 160 + x];
            let top = matches!(c, '▀' | '█');
            let bot = matches!(c, '▄' | '█');
            for (lit, row) in [(top, 2 * y), (bot, 2 * y + 1)] {
                if lit != (px[row * 160 + x] != bg) {
                    mismatch += 1;
                }
            }
        }
    }
    assert_eq!(
        mismatch, 0,
        "lit/unlit pixels disagree with reference-dmg.png"
    );
}

#[test]
fn synthetic_frame_uses_the_documented_half_blocks() {
    let mut frame = vec![0u8; 160 * 144];
    let chars = term::half_block_chars(&frame);
    assert!(
        chars.iter().all(|&c| c == ' '),
        "all-white frame must be spaces"
    );
    frame[0] = 1; // GB row 0, col 0 lit; row 1 white
    assert_eq!(term::half_block_chars(&frame)[0], '▀');
    frame[160] = 1; // GB row 1 also lit → both halves
    assert_eq!(term::half_block_chars(&frame)[0], '█');
    frame[0] = 0; // top white again → bottom only
    assert_eq!(term::half_block_chars(&frame)[0], '▄');
}

#[test]
fn screen_text_carries_the_status_line() {
    let frame = vec![0u8; 160 * 144];
    let text = term::screen_text(&frame, "DMG-ACID2");
    assert!(
        text.contains("DMG-ACID2"),
        "status line must show the title"
    );
    assert_eq!(text.lines().count(), 73, "72 picture rows + 1 status row");
    // Every line exactly 160 VISIBLE cells, none ending in a trimmable ASCII
    // space (tmux's capture would shrink the frame otherwise). Escape
    // sequences are not cells — counting them as cells is what left rows with
    // SGR short of 160 cells, so their tails kept stale content (T1).
    for (i, line) in text.lines().enumerate() {
        let line = if i == 0 {
            line.strip_prefix("\x1b[H").unwrap_or(line)
        } else {
            line
        };
        assert_eq!(visible_cells(line), 160, "line {i} is not 160 cells");
        assert!(!line.ends_with(' '), "line {i} ends with a space");
    }
}

/// A 122×40 window is wider than the 80-column picture an 80×24 layout
/// draws, and a black title row ends on a black cell. The right margin
/// must still be white, and the status line must be black on white —
/// otherwise the margin and the status inherit the picture's black and
/// disappear into a black terminal.
#[test]
fn side_margin_and_status_stay_readable_on_a_black_frame() {
    let frame = vec![3u8; 160 * 144];
    let cols = 122u16;
    let rows = 40u16;
    let text = term::screen_text_sized(&frame, "POKEMON RED", cols, rows).expect("122x40 layout");
    let grid = paint_cells(&text, cols as usize, rows as usize);
    assert_eq!(grid.len(), rows as usize, "every window row is painted");
    let layout = term::layout(cols, rows).expect("122x40 layout");
    let right = layout.off_x + layout.pic_cols;
    assert!(right < cols as usize, "122x40 keeps a right margin");
    for (y, row) in grid.iter().enumerate().take(layout.pic_rows) {
        assert_eq!(row.len(), cols as usize, "row {y} is not {cols} cells");
        for (x, (ch, _, bg)) in row.iter().enumerate().skip(right) {
            assert_eq!(
                *bg,
                (255, 255, 255),
                "row {y} col {x} margin bg {bg:?} ch {ch:?}"
            );
        }
    }
    let status = &grid[layout.pic_rows];
    assert_eq!(status.len(), cols as usize);
    let title: String = status.iter().map(|(ch, _, _)| *ch).collect();
    assert!(title.contains("POKEMON RED"), "status text {title:?}");
    for (x, (ch, fg, bg)) in status.iter().enumerate() {
        assert_eq!(*fg, (0, 0, 0), "status col {x} fg {fg:?} ch {ch:?}");
        assert_eq!(*bg, (255, 255, 255), "status col {x} bg {bg:?} ch {ch:?}");
    }
}

type Cell = (char, (u8, u8, u8), (u8, u8, u8));

/// Replay the half-block stream into cells of (glyph, fg, bg).
fn paint_cells(text: &str, cols: usize, rows: usize) -> Vec<Vec<Cell>> {
    let mut grid = vec![vec![(' ', (255, 255, 255), (0, 0, 0)); cols]; rows];
    let mut row = 0usize;
    let mut col = 0usize;
    let mut fg = (255, 255, 255);
    let mut bg = (0, 0, 0);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                let mut seq = String::new();
                for c2 in chars.by_ref() {
                    if c2.is_ascii_alphabetic() {
                        if c2 == 'H' {
                            row = 0;
                            col = 0;
                        } else if c2 == 'm' {
                            let parts: Vec<&str> = seq.split(';').collect();
                            let mut i = 0;
                            while i < parts.len() {
                                if (parts[i] == "38" || parts[i] == "48")
                                    && parts.get(i + 1) == Some(&"2")
                                    && i + 4 < parts.len()
                                {
                                    let rgb = (
                                        parts[i + 2].parse().unwrap_or(0),
                                        parts[i + 3].parse().unwrap_or(0),
                                        parts[i + 4].parse().unwrap_or(0),
                                    );
                                    if parts[i] == "38" {
                                        fg = rgb;
                                    } else {
                                        bg = rgb;
                                    }
                                    i += 5;
                                } else {
                                    i += 1;
                                }
                            }
                        }
                        break;
                    }
                    seq.push(c2);
                }
            }
            continue;
        }
        if c == '\r' {
            col = 0;
            continue;
        }
        if c == '\n' {
            row += 1;
            continue;
        }
        if row < rows && col < cols {
            grid[row][col] = (c, fg, bg);
        }
        col += 1;
    }
    grid
}

/// Characters a terminal shows: bytes outside SGR escape sequences
/// (ESC ... m, the only escapes screen_text emits).
fn visible_cells(line: &str) -> usize {
    let mut n = 0;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c2 in chars.by_ref() {
                if c2 == 'm' {
                    break;
                }
            }
        } else {
            n += 1;
        }
    }
    n
}
