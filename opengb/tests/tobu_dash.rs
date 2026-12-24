//! M7-dash-cardinal: Tobu dash in the 4 cardinal directions on
//! deterministic `--input` replay. Each dash script shares the committed
//! gameplay entry (`Start` at frames 1912 and 2032) and diverges from its
//! paired control at frame 2200 by exactly the A bit (`0x01`, Tobu's
//! `KEY_DASH`): Left `0x20` vs `0x21`, Right `0x10` vs `0x11`, Up `0x40`
//! vs `0x41`, Down `0x80` vs `0x81`, held through frame 2260. Because every
//! run starts from the same frame, a dash vs its control must differ for
//! the A press itself to explain it, and a repeated control must be
//! `identical`. Judged with the independent `checks/png.py` reader, not
//! this project's parser.

use std::path::PathBuf;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn work_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opengb-tobu-dash-{}", std::process::id()));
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
fn each_cardinal_dash_differs_from_its_control() {
    let dir = work_dir();
    let rom = dir.join("tobu.gb");
    std::fs::copy(format!("{}/roms/tobu.gb", repo_root()), &rom).unwrap();
    let root = repo_root();
    let inputs = [
        ("left-ctl", "tobu-dash-left-control.input"),
        ("left-ctl2", "tobu-dash-left-control.input"),
        ("left", "tobu-dash-left.input"),
        ("right-ctl", "tobu-dash-right-control.input"),
        ("right", "tobu-dash-right.input"),
        ("up-ctl", "tobu-dash-up-control.input"),
        ("up", "tobu-dash-up.input"),
        ("down-ctl", "tobu-dash-down-control.input"),
        ("down", "tobu-dash-down.input"),
    ];
    let mut shots: Vec<(&str, PathBuf)> = Vec::new();
    for (name, input) in inputs {
        let shot = dir.join(format!("{name}.png"));
        shoot(&dir, &rom, &shot, &format!("{root}/checks/{input}"));
        shots.push((name, shot));
    }
    let get = |name: &str| shots.iter().find(|(n, _)| *n == name).unwrap().1.clone();
    assert_eq!(
        png_cmp(&get("left-ctl"), &get("left-ctl2")),
        "identical",
        "repeated control replay must be deterministic"
    );
    for (ctl, dash) in [
        ("left-ctl", "left"),
        ("right-ctl", "right"),
        ("up-ctl", "up"),
        ("down-ctl", "down"),
    ] {
        assert_ne!(
            png_cmp(&get(ctl), &get(dash)),
            "identical",
            "{dash} dash must differ from its {ctl} control"
        );
    }
}
