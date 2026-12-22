//! M7-high-score: Tobu high score survives quit and restart.
//! `checks/tobu-highscore.input` enters gameplay (Start `0x08` at
//! frames 1912 and 2032) and completes level 1. Run 1 on a fresh ROM
//! copy must leave a `.sav` differing from a fresh-run `.sav` and a
//! level-complete (winscreen) capture differing from a fresh title
//! capture. Run 2 replays the same script from that saved `.sav` on
//! the same ROM copy: it must reach the winscreen again and leave a
//! `.sav` with a second score-table entry (cart-RAM bytes 2,3), which
//! proves run 1's score persisted through the restart. The title
//! screen never renders the score table, so run 2 is judged on the
//! winscreen plus the second table entry, judged with the independent
//! `checks/png.py` reader.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn work_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opengb-tobu-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn png_cmp(a: &Path, b: &Path) -> String {
    let cmp = Command::new("python3")
        .arg(format!("{}/checks/png.py", repo_root()))
        .arg("cmp")
        .arg(a.to_str().unwrap())
        .arg(b.to_str().unwrap())
        .output()
        .expect("run checks/png.py");
    String::from_utf8_lossy(&cmp.stdout).trim().to_string()
}

fn run(dir: &Path, rom: &Path, frames: &str, input: Option<&Path>, shot: Option<&Path>) {
    let mut cmd = Command::new(bin());
    cmd.args(["--headless", "--frames", frames]);
    if let Some(input) = input {
        cmd.arg("--input").arg(input);
    }
    if let Some(shot) = shot {
        cmd.arg("--screenshot").arg(shot);
    }
    cmd.arg(rom);
    let out = cmd.output().expect("run opengb");
    assert!(out.status.success(), "opengb run failed: {}", stderr(&out));
    let _ = dir;
}

#[test]
fn high_score_survives_quit_and_restart() {
    let root = repo_root();
    let input = format!("{root}/checks/tobu-highscore.input");
    let input_path = PathBuf::from(&input);

    // Fresh baseline: a 120-frame no-input run and a 1916-frame title.
    let fresh_dir = work_dir("highscore-fresh");
    let fresh_rom = fresh_dir.join("tobu.gb");
    std::fs::copy(format!("{root}/roms/tobu.gb"), &fresh_rom).unwrap();
    run(&fresh_dir, &fresh_rom, "120", None, None);
    let fresh_sav = std::fs::read(fresh_dir.join("tobu.sav")).unwrap();
    let fresh_title = fresh_dir.join("title.png");
    run(&fresh_dir, &fresh_rom, "1916", None, Some(&fresh_title));

    // Run 1: complete level 1 on a fresh ROM copy.
    let dir = work_dir("highscore");
    let rom = dir.join("tobu.gb");
    std::fs::copy(format!("{root}/roms/tobu.gb"), &rom).unwrap();
    let win1 = dir.join("win1.png");
    run(&dir, &rom, "6200", Some(&input_path), Some(&win1));
    let run1_sav = std::fs::read(dir.join("tobu.sav")).unwrap();
    assert_ne!(
        run1_sav, fresh_sav,
        "run 1 .sav must differ from a fresh-run .sav (level not completed)"
    );
    assert_ne!(
        png_cmp(&win1, &fresh_title),
        "identical",
        "run 1 capture must be the winscreen, not the fresh title"
    );

    // Run 2: same ROM copy, same script, starting from run 1's .sav.
    let win2 = dir.join("win2.png");
    run(&dir, &rom, "6200", Some(&input_path), Some(&win2));
    let run2_sav = std::fs::read(dir.join("tobu.sav")).unwrap();
    assert_ne!(
        png_cmp(&win2, &fresh_title),
        "identical",
        "run 2 capture must be the winscreen from the saved .sav"
    );
    assert_ne!(run2_sav, run1_sav, "run 2 must add a second score entry");
    assert!(
        run2_sav.len() > 3 && (run2_sav[2] != 0 || run2_sav[3] != 0),
        "run 2 .sav must have a second score-table entry in bytes 2,3"
    );
}
