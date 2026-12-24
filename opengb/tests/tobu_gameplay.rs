//! M7-move-prereq-2: `checks/tobu-gameplay.input` drives Tobu from its
//! ~1916-frame title phase into gameplay deterministically. Two presses
//! of Start (0x08) — first leaves the title, second enters gameplay,
//! mirroring the 32 s / Enter / 2 s / Enter entry in
//! `checks/acceptance-m7.sh` — timed so gameplay is entered by frame
//! 2200. Two `--input` runs at 2200 frames must be byte-identical
//! screenshots and must differ from a no-`--input` run, on a fresh ROM
//! copy with no `.sav` carried between runs. Judged with the
//! independent `checks/png.py` reader, not this project's parser.

use std::path::PathBuf;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn work_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "opengb-tobu-gameplay-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn png_cmp(a: &std::path::Path, b: &std::path::Path) -> String {
    let cmp = Command::new("python3")
        .arg(format!("{}/checks/png.py", repo_root()))
        .arg("cmp")
        .arg(a.to_str().unwrap())
        .arg(b.to_str().unwrap())
        .output()
        .expect("run checks/png.py");
    String::from_utf8_lossy(&cmp.stdout).trim().to_string()
}

/// Run one 2200-frame headless screenshot on the copied ROM, with no
/// `.sav` carried over. `with_input` selects the committed script.
fn shoot(dir: &std::path::Path, rom: &std::path::Path, shot: &std::path::Path, with_input: bool) {
    let _ = std::fs::remove_file(dir.join("tobu.sav"));
    let mut args: Vec<String> = vec!["--headless".into(), "--frames".into(), "2200".into()];
    if with_input {
        args.extend([
            "--input".into(),
            format!("{}/checks/tobu-gameplay.input", repo_root()),
        ]);
    }
    args.extend([
        "--screenshot".into(),
        shot.to_str().unwrap().into(),
        rom.to_str().unwrap().into(),
    ]);
    let out = Command::new(bin())
        .args(&args)
        .output()
        .expect("run opengb");
    assert!(out.status.success(), "opengb run failed: {}", stderr(&out));
}

#[test]
fn gameplay_entry_is_deterministic_and_reaches_gameplay() {
    let dir = work_dir("entry");
    let rom = dir.join("tobu.gb");
    std::fs::copy(format!("{}/roms/tobu.gb", repo_root()), &rom).unwrap();
    let (a, b, no_input) = (
        dir.join("a.png"),
        dir.join("b.png"),
        dir.join("no-input.png"),
    );
    shoot(&dir, &rom, &a, true);
    shoot(&dir, &rom, &b, true);
    shoot(&dir, &rom, &no_input, false);
    assert_eq!(
        png_cmp(&a, &b),
        "identical",
        "two --input runs at 2200 frames must be byte-identical"
    );
    assert_ne!(
        png_cmp(&a, &no_input),
        "identical",
        "--input gameplay entry must differ from a no---input title run"
    );
}
