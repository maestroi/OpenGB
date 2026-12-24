//! gb-core: pure Game Boy (DMG) core — no I/O, memory-safe by construction
//! (GOAL.md constraints).

pub mod cartridge;
pub mod cpu;
pub mod gb;
pub mod mmu;
pub mod ppu;
pub mod state;
