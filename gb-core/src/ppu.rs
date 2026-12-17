//! ppu.rs — DMG line renderer (M3b): at every line boundary it renders the
//! scanline that just ended — after that line's CPU phase, so register writes
//! made by that line's interrupt handlers are in effect (dmg-acid2 rewrites
//! LCDC/WX/SCX per line through LYC interrupts) — then advances LY and raises
//! the interrupts for the new line. Per Pan Docs ("Rendering", "LCDC",
//! "STAT", "Window behavior", "OAM") and dmg-acid2's README a line-based
//! renderer is enough: no dot-level fetcher. Framebuffer values are shade
//! indices 0–3 (lightest to darkest, GOAL conventions); the pre-palette
//! BG/window colour indices are kept per pixel for object priority.

pub const CYCLES_PER_LINE: u32 = 456;
pub const LINES_PER_FRAME: u32 = 154; // 144 visible + 10 VBlank (Pan Docs)

pub struct Ppu {
    line_cycles: u32,
    ly: u8,
    frame: [u8; 160 * 144],
    colors: [u8; 160 * 144],
    window_line: u8, // the window's own line counter
    wy_latched: bool,
}

impl Default for Ppu {
    fn default() -> Self {
        Self::new()
    }
}

impl Ppu {
    pub fn new() -> Ppu {
        Ppu {
            line_cycles: 0,
            ly: 0,
            frame: [0; 160 * 144],
            colors: [0; 160 * 144],
            window_line: 0,
            wy_latched: false,
        }
    }

    /// Cycles already spent on the current line; gb.rs interleaves CPU and PPU
    /// one scanline at a time with this.
    pub fn line_cycles(&self) -> u32 {
        self.line_cycles
    }

    /// Consume `cycles`; at every 456-cycle boundary the line that just
    /// ended is rendered and LY advances.
    pub fn step(&mut self, mmu: &mut crate::mmu::Mmu, cycles: u32) {
        let mut total = self.line_cycles + cycles;
        while total >= CYCLES_PER_LINE {
            total -= CYCLES_PER_LINE;
            self.end_line(mmu);
        }
        self.line_cycles = total;
    }

    pub fn frame(&self) -> &[u8] {
        &self.frame
    }

    /// Line boundary: render the line that just ended (its CPU phase is
    /// over, so per-line register writes have landed), then advance LY and
    /// set up STAT/LYC bookkeeping and interrupts for the new line.
    fn end_line(&mut self, mmu: &mut crate::mmu::Mmu) {
        let ly = self.ly;
        let lcdc = mmu.io_get(0x40);
        if ly < 144 {
            if lcdc & 0x80 != 0 {
                self.render_line(mmu, ly, lcdc);
            } else {
                // LCD off: blank white (shade 0).
                let row = ly as usize * 160;
                for x in 0..160 {
                    self.frame[row + x] = 0;
                    self.colors[row + x] = 0;
                }
            }
        }
        self.ly = if ly + 1 >= LINES_PER_FRAME as u8 {
            0
        } else {
            ly + 1
        };
        let nly = self.ly;
        // Window "Y condition" (Pan Docs, Window behavior): cleared each
        // VBlank, set when the scanline where LY == WY begins, latched for
        // the rest of the frame; the window's own line counter resets at the
        // frame boundary.
        if nly == 0 {
            self.window_line = 0;
            self.wy_latched = false;
        } else if nly >= 144 {
            self.wy_latched = false;
        } else if nly == mmu.io_get(0x4A) {
            self.wy_latched = true;
        }
        let lyc_eq = nly == mmu.io_get(0x45);
        // STAT: bits 1–0 PPU mode (0 when the LCD is off), bit 2 LYC==LY;
        // bits 3–7 (interrupt selects, reserved) are whatever the CPU wrote.
        let mode = if lcdc & 0x80 == 0 {
            0
        } else if nly >= 144 {
            1
        } else {
            3
        };
        let stat = (mmu.io_get(0x41) & 0b1111_0000) | (u8::from(lyc_eq) << 2) | mode;
        mmu.io_set(0x41, stat);
        mmu.io_set(0x44, nly);
        // Interrupts for the new line: VBlank sets IF bit 0 at LY==144; STAT
        // sources set IF bit 1 per their select bits — 6: LYC==LY, 5: mode 2
        // (each visible line start), 4: mode 1 (VBlank), 3: mode 0 (each line
        // start). Bits stay set until the CPU acknowledges them.
        let mut iflag = mmu.io_get(0x0F);
        if nly == 144 {
            iflag |= 0x01;
        }
        let stat_req = (lyc_eq && stat & 0x40 != 0)
            || if nly >= 144 {
                stat & 0x10 != 0
            } else {
                stat & 0x28 != 0
            };
        if stat_req {
            iflag |= 0x02;
        }
        mmu.io_set(0x0F, iflag);
    }

    /// One visible scanline: background, window over it, objects over both.
    fn render_line(&mut self, mmu: &crate::mmu::Mmu, ly: u8, lcdc: u8) {
        let row = ly as usize * 160;
        let bg_on = lcdc & 0x01 != 0;
        let bgp = mmu.io_get(0x47);
        let scy = u16::from(mmu.io_get(0x42));
        let scx = u16::from(mmu.io_get(0x43));
        let wx = mmu.io_get(0x4B);
        let bg_map: u16 = if lcdc & 0x08 != 0 { 0x9C00 } else { 0x9800 };
        let win_map: u16 = if lcdc & 0x40 != 0 { 0x9C00 } else { 0x9800 };
        // LCDC.4: 0 = $8800–97FF signed addressing, 1 = $8000–8FFF unsigned.
        let signed = lcdc & 0x10 == 0;
        let window_on = bg_on && lcdc & 0x20 != 0 && self.wy_latched && wx <= 166;
        let mut window_drawn = false;
        let ysrc = u16::from(ly) + scy;
        let map_row = (ysrc / 8) & 31;
        let fine_y = (ysrc % 8) as u8;
        let w_map_row = (u16::from(self.window_line) / 8) & 31;
        let w_fine_y = self.window_line % 8;
        for x in 0..160usize {
            let mut color = 0u8;
            if bg_on {
                if window_on && x as i16 >= i16::from(wx) - 7 {
                    let wpx = x as i16 - (i16::from(wx) - 7);
                    let tile = mmu.read(win_map + w_map_row * 32 + (((wpx as u16) / 8) & 31));
                    color = tile_pixel(mmu, tile, w_fine_y, (wpx % 8) as u8, signed);
                    window_drawn = true;
                } else {
                    let xsrc = x as u16 + scx;
                    let tile = mmu.read(bg_map + map_row * 32 + ((xsrc / 8) & 31));
                    color = tile_pixel(mmu, tile, fine_y, (xsrc % 8) as u8, signed);
                }
            }
            self.colors[row + x] = color;
            self.frame[row + x] = if bg_on { (bgp >> (2 * color)) & 3 } else { 0 };
        }
        if window_drawn {
            self.window_line = self.window_line.wrapping_add(1);
        }
        if lcdc & 0x02 != 0 {
            self.render_objects(mmu, ly, lcdc);
        }
    }

    /// Objects: the OAM scan picks the first 10 by Y (OAM order; off-screen X
    /// still counts), drawing priority is lower X first then OAM index, the
    /// first non-transparent object pixel of a column wins, and only then does
    /// that object's bit 7 "behind BG colours 1–3" apply. Object tiles always
    /// use the unsigned $8000 area (Pan Docs, OAM).
    fn render_objects(&mut self, mmu: &crate::mmu::Mmu, ly: u8, lcdc: u8) {
        let h: i16 = if lcdc & 0x04 != 0 { 16 } else { 8 };
        let mut sel: [(u8, u8, u8, u8); 10] = [(0, 0, 0, 0); 10]; // x, y, tile, flags
        let mut n = 0usize;
        let lyl = i16::from(ly);
        for idx in 0..40u16 {
            if n == 10 {
                break;
            }
            let base = 0xFE00 + idx * 4;
            let y = mmu.read(base);
            let top = i16::from(y) - 16;
            if lyl >= top && lyl < top + h {
                sel[n] = (
                    mmu.read(base + 1),
                    y,
                    mmu.read(base + 2),
                    mmu.read(base + 3),
                );
                n += 1;
            }
        }
        // Stable sort by X keeps OAM order for equal X (drawing priority).
        sel[..n].sort_by_key(|s| s.0);
        let row = ly as usize * 160;
        for x in 0..160usize {
            for &(ox, oy, tile, flags) in sel.iter().take(n) {
                let col = x as i16 - (i16::from(ox) - 8);
                if !(0..8).contains(&col) {
                    continue;
                }
                let mut r = lyl - (i16::from(oy) - 16);
                if flags & 0x40 != 0 {
                    r = h - 1 - r; // bit 6: Y flip
                }
                let (t, rt) = if h == 16 {
                    ((tile & 0xFE) + u8::from(r >= 8), (r % 8) as u8) // bit 0 ignored
                } else {
                    (tile, r as u8)
                };
                let col_src = if flags & 0x20 != 0 {
                    7 - col as u8 // bit 5: X flip
                } else {
                    col as u8
                };
                let addr = 0x8000 + u16::from(t) * 16 + u16::from(rt) * 2;
                let bit = 7 - col_src;
                let lo = mmu.read(addr);
                let hi = mmu.read(addr + 1);
                let color = ((lo >> bit) & 1) | (((hi >> bit) & 1) << 1);
                if color == 0 {
                    continue; // transparent: a lower-priority object may win
                }
                let obp = mmu.io_get(if flags & 0x10 != 0 { 0x49 } else { 0x48 });
                if flags & 0x80 == 0 || self.colors[row + x] == 0 {
                    self.frame[row + x] = (obp >> (2 * color)) & 3;
                }
                break;
            }
        }
    }
}

/// 2bpp tile row fetch: colour index of pixel `col` (0 = left) of `row`
/// (0–7); `signed` picks the LCDC.4 addressing mode.
fn tile_pixel(mmu: &crate::mmu::Mmu, tile: u8, row: u8, col: u8, signed: bool) -> u8 {
    let addr = if signed {
        (0x9000i32 + i32::from(tile as i8) * 16) as u16
    } else {
        0x8000 + u16::from(tile) * 16
    };
    let lo = mmu.read(addr + u16::from(row) * 2);
    let hi = mmu.read(addr + u16::from(row) * 2 + 1);
    let bit = 7 - col;
    ((lo >> bit) & 1) | (((hi >> bit) & 1) << 1)
}
