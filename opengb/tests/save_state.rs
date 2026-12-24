//! M1a walking skeleton: headless `--save-state FILE` / `--load-state FILE`.
//! A 300-frame run saves a state; a second process loads it and continues.
//! Ground truth is the whole-run comparison GOAL.md outcome 1 states: the
//! split run (300 + load + 300) must end with the same `--screenshot`
//! pixels (byte-identical PNGs from the same encoder), the same
//! `--dump-state` report, and the same `.sav` cartridge RAM as one
//! 600-frame run — never a golden recorded from this program alone.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opengb-save-state-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // A copy of the ROM so the `.sav` lands in the scratch dir, not roms/.
    let rom = dir.join("tobu.gb");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/tobu.gb"),
        &rom,
    )
    .unwrap();
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    let out = Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run opengb");
    assert!(
        out.status.success(),
        "opengb {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

/// One 600-frame run: screenshot, dump-state report and `.sav`.
fn whole_run(dir: &Path) -> (Vec<u8>, String, Vec<u8>) {
    let rom = dir.join("tobu.gb");
    run(
        dir,
        &[
            "--headless",
            "--frames",
            "600",
            "--screenshot",
            "whole.png",
            "--dump-state",
            "whole.state",
            rom.to_str().unwrap(),
        ],
    );
    let png = std::fs::read(dir.join("whole.png")).unwrap();
    let dump = std::fs::read_to_string(dir.join("whole.state")).unwrap();
    let sav = std::fs::read(dir.join("tobu.sav")).unwrap();
    (png, dump, sav)
}

/// 300 frames saved, then a NEW process loads the state and runs 300 more.
fn split_run(dir: &Path) -> (Vec<u8>, String, Vec<u8>) {
    let rom = dir.join("tobu.gb");
    run(
        dir,
        &[
            "--headless",
            "--frames",
            "300",
            "--save-state",
            "s.state",
            rom.to_str().unwrap(),
        ],
    );
    assert!(
        std::fs::metadata(dir.join("s.state")).unwrap().len() > 0,
        "--save-state wrote an empty state file"
    );
    run(
        dir,
        &[
            "--headless",
            "--frames",
            "300",
            "--load-state",
            "s.state",
            "--screenshot",
            "split.png",
            "--dump-state",
            "split.state",
            rom.to_str().unwrap(),
        ],
    );
    let png = std::fs::read(dir.join("split.png")).unwrap();
    let dump = std::fs::read_to_string(dir.join("split.state")).unwrap();
    let sav = std::fs::read(dir.join("tobu.sav")).unwrap();
    (png, dump, sav)
}

#[test]
fn split_run_ends_where_the_whole_run_ends() {
    let a = scratch("whole");
    let b = scratch("split");
    let (whole_png, whole_dump, whole_sav) = whole_run(&a);
    let (split_png, split_dump, split_sav) = split_run(&b);
    assert_eq!(
        whole_png, split_png,
        "split run's screenshot differs from the 600-frame run's"
    );
    assert_eq!(whole_dump, split_dump, "--dump-state report differs");
    assert_eq!(
        whole_sav, split_sav,
        "battery .sav after the loaded run differs from the whole run's"
    );
}

#[test]
fn state_survives_a_restart_of_the_same_run() {
    // Save at 300, load in a second process, save again at 600: the two
    // state files must be byte-identical (the machine is in the same
    // moment), proving capture/restore is exact, not just close.
    let dir = scratch("restart");
    let rom = dir.join("tobu.gb");
    run(
        &dir,
        &[
            "--headless",
            "--frames",
            "300",
            "--save-state",
            "a.state",
            rom.to_str().unwrap(),
        ],
    );
    run(
        &dir,
        &[
            "--headless",
            "--frames",
            "300",
            "--load-state",
            "a.state",
            "--save-state",
            "b.state",
            rom.to_str().unwrap(),
        ],
    );
    run(
        &dir,
        &[
            "--headless",
            "--frames",
            "600",
            "--save-state",
            "c.state",
            rom.to_str().unwrap(),
        ],
    );
    let b = std::fs::read(dir.join("b.state")).unwrap();
    let c = std::fs::read(dir.join("c.state")).unwrap();
    assert_eq!(
        b, c,
        "state saved after load differs from a whole 600-frame save"
    );
}
