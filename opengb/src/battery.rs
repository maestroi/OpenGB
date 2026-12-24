//! M5 battery saves: the `.sav` file beside the ROM. All I/O lives
//! here in `opengb` — `gb-core` stays pure and only exposes the raw
//! cartridge-RAM image (`Gb::cart_ram` / `Gb::load_cart_ram`).
//!
//! For types ending `+BATTERY` (GOAL.md, header $0147 via
//! `Cartridge::has_battery`), the file is `<ROM name>.sav` in the
//! ROM's folder, the raw cartridge RAM byte for byte, sized by
//! header $0149 (`Cartridge::sizes`). A missing file is a fresh
//! cartridge (no warning); a wrong-size file gives exactly one
//! warning line on stderr and a fresh cartridge — never a panic.
//! Either way the cartridge has a save target: the run writes the
//! RAM back to it on quit / at the end of a headless run.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gb_core::cartridge::Cartridge;

/// A battery save target: where to write, and the initial RAM image
/// if a valid `.sav` existed. `initial: None` means fresh cartridge
/// — no file, or a wrong-size file (already warned about once).
pub struct LoadedSave {
    pub path: PathBuf,
    pub initial: Option<Vec<u8>>,
}

/// `<ROM name>.sav` beside the ROM (extension replaced).
pub fn sav_path(rom: &Path) -> PathBuf {
    rom.with_extension("sav")
}

/// The save target for `rom`, if the cartridge has a battery with
/// RAM. The initial image is `Some` only when the `.sav` exists at
/// the header-$0149 size; a wrong-size file warns once and yields
/// a fresh cartridge.
pub fn load(cart: &Cartridge, rom: &Path) -> Option<LoadedSave> {
    if !cart.has_battery() {
        return None;
    }
    let want = cart.sizes().1 as usize;
    if want == 0 {
        return None;
    }
    let path = sav_path(rom);
    let initial = match fs::read(&path) {
        Ok(data) if data.len() == want => Some(data),
        Ok(data) => {
            eprintln!(
                "opengb: warning: {} is {} bytes, want {want} for this cartridge — starting with a fresh cartridge",
                path.display(),
                data.len()
            );
            None
        }
        Err(_) => None, // missing (or unreadable): fresh cartridge
    };
    Some(LoadedSave { path, initial })
}

/// Write the raw cartridge-RAM image to `path`, byte for byte,
/// replacing any previous save.
pub fn save(path: &Path, ram: &[u8]) -> io::Result<()> {
    fs::write(path, ram)
}
