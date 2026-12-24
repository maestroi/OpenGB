//! Goal 3 M3: bad states are refused politely (GOAL outcome 3). A state of
//! another game, a cut-off file, changed bytes and a foreign format version
//! each give one line saying what is wrong; with `--load-state` the exit
//! code is 1; never a panic, never a half-loaded game. Ground truth is the
//! refusal itself (one stderr line + rc 1) and, for the half-load leg, the
//! machine's own bytes: after a refused load `Gb::save_state()` must equal
//! the pre-load snapshot exactly.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn rom(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../roms/")
        .join(name)
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opengb-m3-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run opengb")
}

/// A 300-frame tobu state in `dir`, returned as the file path.
fn saved_state(dir: &Path) -> PathBuf {
    std::fs::copy(rom("tobu.gb"), dir.join("tobu.gb")).unwrap();
    let out = run(
        dir,
        &[
            "--headless",
            "--frames",
            "300",
            "--save-state",
            "s.state",
            "tobu.gb",
        ],
    );
    assert!(
        out.status.success(),
        "save failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    dir.join("s.state")
}

/// One stderr line, saying `needle`, no panic, exit code 1.
fn refused(out: &Output, needle: &str) {
    assert_eq!(
        out.status.code(),
        Some(1),
        "exit code must be 1, got {:?}",
        out.status.code()
    );
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        !err.contains("panicked"),
        "a refused state must never panic: {err}"
    );
    let lines: Vec<&str> = err.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(
        lines.len(),
        1,
        "one line saying what is wrong, got: {err:?}"
    );
    assert!(
        lines[0].contains(needle),
        "line must say {needle:?}, got: {}",
        lines[0]
    );
}

#[test]
fn changed_bytes_refused() {
    let dir = scratch("changed");
    let path = saved_state(&dir);
    let mut data = std::fs::read(&path).unwrap();
    // Flip one byte in the middle of the payload — a changed byte must be
    // caught, never loaded as a game moment.
    let mid = data.len() / 2;
    data[mid] ^= 0xFF;
    std::fs::write(&path, &data).unwrap();
    let out = run(
        &dir,
        &[
            "--headless",
            "--frames",
            "10",
            "--load-state",
            "s.state",
            "tobu.gb",
        ],
    );
    refused(&out, "damaged");
}

#[test]
fn foreign_version_refused() {
    let dir = scratch("version");
    let path = saved_state(&dir);
    let mut data = std::fs::read(&path).unwrap();
    data[4..6].copy_from_slice(&999u16.to_le_bytes()); // a foreign format version
    std::fs::write(&path, &data).unwrap();
    let out = run(
        &dir,
        &[
            "--headless",
            "--frames",
            "10",
            "--load-state",
            "s.state",
            "tobu.gb",
        ],
    );
    refused(&out, "version");
}

#[test]
fn another_game_refused() {
    let dir = scratch("other");
    saved_state(&dir); // tobu's state
    std::fs::copy(rom("libbet.gb"), dir.join("libbet.gb")).unwrap();
    let out = run(
        &dir,
        &[
            "--headless",
            "--frames",
            "10",
            "--load-state",
            "s.state",
            "libbet.gb",
        ],
    );
    refused(&out, "another game");
}

#[test]
fn cut_off_refused() {
    let dir = scratch("cut");
    let path = saved_state(&dir);
    let data = std::fs::read(&path).unwrap();
    std::fs::write(&path, &data[..data.len() / 2]).unwrap();
    let out = run(
        &dir,
        &[
            "--headless",
            "--frames",
            "10",
            "--load-state",
            "s.state",
            "tobu.gb",
        ],
    );
    refused(&out, "cut off");
}

#[test]
fn valid_state_control() {
    // The refusals above discriminate: an untouched state still loads.
    let dir = scratch("control");
    saved_state(&dir);
    let out = run(
        &dir,
        &[
            "--headless",
            "--frames",
            "10",
            "--load-state",
            "s.state",
            "tobu.gb",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn no_half_load_after_refused_load() {
    // In-process: a refused load leaves the machine exactly as it was —
    // never a half-loaded game (GOAL outcome 3).
    let cart = Cartridge::load(&std::fs::read(rom("tobu.gb")).unwrap()).unwrap();
    let mut gb = Gb::new(&cart);
    for _ in 0..60 {
        gb.step(CYCLES_PER_FRAME);
    }
    let good = gb.save_state();

    // A cut-off payload is refused ...
    let half = good.len() / 2;
    assert!(gb.load_state(&good[..half]).is_err());
    assert_eq!(
        gb.save_state(),
        good,
        "a cut-off load left the machine half-loaded"
    );

    // ... and so is another game's payload (title mismatch).
    let lcart = Cartridge::load(&std::fs::read(rom("libbet.gb")).unwrap()).unwrap();
    let mut lgb = Gb::new(&lcart);
    for _ in 0..60 {
        lgb.step(CYCLES_PER_FRAME);
    }
    let lgood = lgb.save_state();
    assert!(lgb.load_state(&good).is_err());
    assert_eq!(
        lgb.save_state(),
        lgood,
        "another game's state left the machine half-loaded"
    );
}
