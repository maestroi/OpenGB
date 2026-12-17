//! PPU: line renderer placeholder for M3a — advances LY (456 cycles/line,
//! 152 lines/frame) and keeps a blank 160×144 framebuffer (all shade 0).
//! Real tile/object/window rendering lands with M3b/M3; the LY/STAT plumbing
//! here is what acid2's line interrupt and the later renderer build on.

pub const LINES_PER_FRAME: u32 = 152;
pub const CYCLES_PER_LINE: u32 = 456;

pub struct Ppu {
    line_cycles: u32,
    ly: u8,
    frame: [u8; 160 * 144],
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
        }
    }

    /// Consume `cycles`, advancing LY; the framebuffer stays blank until M3b.
    pub fn step(&mut self, mmu: &mut crate::mmu::Mmu, cycles: u32) {
        let mut total = self.line_cycles + cycles;
        while total >= CYCLES_PER_LINE {
            total -= CYCLES_PER_LINE;
            self.ly += 1;
            if self.ly >= LINES_PER_FRAME as u8 {
                self.ly = 0;
            }
        }
        self.line_cycles = total;
        mmu.io_set(0x44, self.ly); // LY
    }

    pub fn frame(&self) -> &[u8] {
        &self.frame
    }
}
