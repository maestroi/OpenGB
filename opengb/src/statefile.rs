//! `statefile.rs` — the OpenGB state file (goal 3): `OGBS` magic + u16 LE
//! format version + u32 LE payload length + u32 LE FNV-1a checksum of the
//! payload + the `Gb::save_state` payload, shared by the CLI
//! (`--save-state`/`--load-state`, `main.rs`) and the terminal's live `F5`/
//! `F9` (`term.rs`, M2). The version lives in the file so another version's
//! states are refused politely (GOAL "Conventions"); the length pins a
//! cut-off file to `state file is cut off` and the checksum catches changed
//! bytes (M3: a bad state gives one line saying what is wrong, never a
//! half-loaded game).

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const MAGIC: &[u8; 4] = b"OGBS";
/// Bumped to 3 with the CGB fields (M4): VRAM/WRAM banks, CRAM, speed and
/// the VDMA moment join the payload, and the PPU's line counter became
/// half-cycles; a version-2 file is a foreign format version, refused with
/// the version line (as version 1 was with the length + checksum header).
pub const VERSION: u16 = 3;
/// magic(4) + version(2) + payload length(4) + checksum(4).
const HEADER: usize = 14;

/// `<ROM name>.state` beside the ROM (extension replaced), like
/// `battery::sav_path` — GOAL.md: one state per game, next to the ROM.
pub fn state_path(rom: &Path) -> PathBuf {
    rom.with_extension("state")
}

/// FNV-1a 32-bit over the payload — the changed-bytes detector (M3).
fn checksum(payload: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in payload {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Read and validate the file, returning the payload (header stripped).
/// Errors name the path, for `main.rs`'s one-line `die`; each bad input
/// (M3) gets its own line: not an OpenGB file, cut off, foreign version,
/// trailing bytes, changed bytes.
pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    let data = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if data.len() < 4 || data[..4] != *MAGIC {
        return Err(format!("{}: not an OpenGB state file", path.display()));
    }
    if data.len() < HEADER {
        return Err(format!("{}: state file is cut off", path.display()));
    }
    let version = u16::from_le_bytes([data[4], data[5]]);
    if version != VERSION {
        return Err(format!(
            "{}: state format version {version}, this build writes {VERSION}",
            path.display()
        ));
    }
    let want = u32::from_le_bytes([data[6], data[7], data[8], data[9]]) as usize;
    let stored = u32::from_le_bytes([data[10], data[11], data[12], data[13]]);
    let payload = &data[HEADER..];
    if payload.len() < want {
        return Err(format!("{}: state file is cut off", path.display()));
    }
    if payload.len() > want {
        return Err(format!("{}: state file has trailing bytes", path.display()));
    }
    if checksum(payload) != stored {
        return Err(format!(
            "{}: state file is damaged (checksum mismatch)",
            path.display()
        ));
    }
    Ok(payload.to_vec())
}

/// Write the file atomically — a temp file beside it, then a rename — so a
/// crash or a full disk never destroys the previous state (GOAL
/// "Conventions").
pub fn write(path: &Path, payload: &[u8]) -> io::Result<()> {
    let mut data = Vec::with_capacity(payload.len() + HEADER);
    data.extend_from_slice(MAGIC);
    data.extend_from_slice(&VERSION.to_le_bytes());
    data.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    data.extend_from_slice(&checksum(payload).to_le_bytes());
    data.extend_from_slice(payload);
    let mut tmp: OsString = path.as_os_str().into();
    tmp.push(".tmp");
    fs::write(&tmp, &data)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
