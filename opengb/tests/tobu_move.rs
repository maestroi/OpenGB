//! M7-move: Tobu Left/Right movement on deterministic `--input` replay.
//! Three scripts share the committed gameplay entry (`Start` at frames
//! 1912 and 2032) and diverge only at frame 2200: the control presses no
//! direction, Left holds `0x20` and Right holds `0x10` through frame 2260.
//! Because every run starts from the same frame, auto-scroll alone cannot
//! explain a difference — control vs Left, control vs Right and Left vs
//! Right must all differ, and a repeated control run must be `identical`.
//! Judged with the independent `checks/png.py` reader, not this project's
//! parser.

use std::path::PathBuf;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn work_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opengb-tobu-move-{}", std::process::id()));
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
fn left_and_right_differ_from_control_and_each_other() {
    let dir = work_dir();
    let rom = dir.join("tobu.gb");
    std::fs::copy(format!("{}/roms/tobu.gb", repo_root()), &rom).unwrap();
    let root = repo_root();
    let (ctl, ctl2, left, right) = (
        dir.join("ctl.png"),
        dir.join("ctl2.png"),
        dir.join("left.png"),
        dir.join("right.png"),
    );
    shoot(
        &dir,
        &rom,
        &ctl,
        &format!("{root}/checks/tobu-move-control.input"),
    );
    shoot(
        &dir,
        &rom,
        &ctl2,
        &format!("{root}/checks/tobu-move-control.input"),
    );
    shoot(
        &dir,
        &rom,
        &left,
        &format!("{root}/checks/tobu-move-left.input"),
    );
    shoot(
        &dir,
        &rom,
        &right,
        &format!("{root}/checks/tobu-move-right.input"),
    );
    assert_eq!(
        png_cmp(&ctl, &ctl2),
        "identical",
        "control replay must be deterministic"
    );
    assert_ne!(
        png_cmp(&ctl, &left),
        "identical",
        "Left must move away from the no-direction control"
    );
    assert_ne!(
        png_cmp(&ctl, &right),
        "identical",
        "Right must move away from the no-direction control"
    );
    assert_ne!(
        png_cmp(&left, &right),
        "identical",
        "Left and Right must land in different places"
    );
}
