//! `statefile.rs` — the OpenGB state file (goal 3): `OGBS` magic + u16 LE
//! format version + `Gb::save_state` payload, shared by the CLI
//! (`--save-state`/`--load-state`, `main.rs`) and the terminal's live `F5`/
//! `F9` (`term.rs`, M2). The version lives in the file so another version's
//! states are refused politely (GOAL "Conventions"); M3 owns the refusal UX.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const MAGIC: &[u8; 4] = b"OGBS";
pub const VERSION: u16 = 1;

/// `<ROM name>.state` beside the ROM (extension replaced), like
/// `battery::sav_path` — GOAL.md: one state per game, next to the ROM.
pub fn state_path(rom: &Path) -> PathBuf {
    rom.with_extension("state")
}

/// Read and validate the file, returning the payload (magic + version
/// stripped). Errors name the path, for `main.rs`'s one-line `die`.
pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    let data = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if data.len() < 6 || data[..4] != *MAGIC {
        return Err(format!("{}: not an OpenGB state file", path.display()));
    }
    let version = u16::from_le_bytes([data[4], data[5]]);
    if version != VERSION {
        return Err(format!(
            "{}: state format version {version}, this build writes {VERSION}",
            path.display()
        ));
    }
    Ok(data[6..].to_vec())
}

/// Write the file atomically — a temp file beside it, then a rename — so a
/// crash or a full disk never destroys the previous state (GOAL
/// "Conventions").
pub fn write(path: &Path, payload: &[u8]) -> io::Result<()> {
    let mut data = Vec::with_capacity(payload.len() + 6);
    data.extend_from_slice(MAGIC);
    data.extend_from_slice(&VERSION.to_le_bytes());
    data.extend_from_slice(payload);
    let mut tmp: OsString = path.as_os_str().into();
    tmp.push(".tmp");
    fs::write(&tmp, &data)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
