//! M7-dash-diagonal: Tobu dash in the 4 diagonal directions on
//! deterministic `--input` replay. Each dash script shares the committed
//! gameplay entry (`Start` at frames 1912 and 2032) and diverges from its
//! paired control at frame 2200 by exactly the A bit (`0x01`, Tobu's
//! `KEY_DASH`): Up+Left `0x60` vs `0x61`, Up+Right `0x50` vs `0x51`,
//! Down+Left `0xA0` vs `0xA1`, Down+Right `0x90` vs `0x91`, held through
//! frame 2260. Because every run starts from the same frame, a dash vs
//! its control must differ for the A press itself to explain it, and a
//! repeated control must be `identical`. Judged with the independent
//! `checks/png.py` reader, not this project's parser.

use std::path::PathBuf;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn work_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opengb-tobu-dashdiag-{}", std::process::id()));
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

fn shoot(dir: &std::path::Path, rom: &std::path::Path, shot: &std::path::Path, input: &str) {
    let _ = std::fs::remove_file(dir.join("tobu.sav"));
    let out = Command::new(bin())
        .args([
            "--headless",
            "--frames",
            "2260",
            "--input",
            input,
            "--screenshot",
            shot.to_str().unwrap(),
            rom.to_str().unwrap(),
        ])
        .output()
        .expect("run opengb");
    assert!(out.status.success(), "opengb run failed: {}", stderr(&out));
}

#[test]
fn each_diagonal_dash_differs_from_its_control() {
    let dir = work_dir();
    let rom = dir.join("tobu.gb");
    std::fs::copy(format!("{}/roms/tobu.gb", repo_root()), &rom).unwrap();
    let root = repo_root();
    let inputs = [
        ("up-left-ctl", "tobu-dashdiag-up-left-control.input"),
        ("up-left-ctl2", "tobu-dashdiag-up-left-control.input"),
        ("up-left", "tobu-dashdiag-up-left.input"),
        ("up-right-ctl", "tobu-dashdiag-up-right-control.input"),
        ("up-right", "tobu-dashdiag-up-right.input"),
        ("down-left-ctl", "tobu-dashdiag-down-left-control.input"),
        ("down-left", "tobu-dashdiag-down-left.input"),
        ("down-right-ctl", "tobu-dashdiag-down-right-control.input"),
        ("down-right", "tobu-dashdiag-down-right.input"),
    ];
    let mut shots: Vec<(&str, PathBuf)> = Vec::new();
    for (name, input) in inputs {
        let shot = dir.join(format!("{name}.png"));
        shoot(&dir, &rom, &shot, &format!("{root}/checks/{input}"));
        shots.push((name, shot));
    }
    let get = |name: &str| shots.iter().find(|(n, _)| *n == name).unwrap().1.clone();
    assert_eq!(
        png_cmp(&get("up-left-ctl"), &get("up-left-ctl2")),
        "identical",
        "repeated control replay must be deterministic"
    );
    for (ctl, dash) in [
        ("up-left-ctl", "up-left"),
        ("up-right-ctl", "up-right"),
        ("down-left-ctl", "down-left"),
        ("down-right-ctl", "down-right"),
    ] {
        assert_ne!(
            png_cmp(&get(ctl), &get(dash)),
            "identical",
            "{dash} dash must differ from its {ctl} control"
        );
    }
}
