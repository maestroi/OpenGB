//! Fix: Tobu high score is shown after restart on the game's
//! high-score screen, not the title. The title never reads the score
//! table (game source: `initTitle`/`enterTitle` in `title.c` touch no
//! `ram_data`); only `_highscoreUpdateScreen` in `highscore.c` draws
//! it, from select-menu selection 6. `checks/tobu-highscore-screen.input`
//! navigates there (Start at 1912, four 10-frame Right pulses 200
//! frames apart, Start at 2900). A 3200-frame capture from a `.sav`
//! scored by `checks/tobu-highscore.input` must differ from a fresh
//! capture at the same frame, judged with the independent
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
fn high_score_shown_on_highscore_screen_after_restart() {
    let root = repo_root();
    let screen_input = PathBuf::from(format!("{root}/checks/tobu-highscore-screen.input"));
    let score_input = PathBuf::from(format!("{root}/checks/tobu-highscore.input"));

    // Fresh: high-score screen with no scored .sav.
    let fresh_dir = work_dir("hs-screen-fresh");
    let fresh_rom = fresh_dir.join("tobu.gb");
    std::fs::copy(format!("{root}/roms/tobu.gb"), &fresh_rom).unwrap();
    let fresh_png = fresh_dir.join("fresh.png");
    run(
        &fresh_dir,
        &fresh_rom,
        "3200",
        Some(&screen_input),
        Some(&fresh_png),
    );

    // Scored: complete level 1 on one ROM copy, then restart the same
    // copy with the high-score-screen script.
    let saved_dir = work_dir("hs-screen-saved");
    let saved_rom = saved_dir.join("tobu.gb");
    std::fs::copy(format!("{root}/roms/tobu.gb"), &saved_rom).unwrap();
    run(&saved_dir, &saved_rom, "6200", Some(&score_input), None);
    let saved_png = saved_dir.join("saved.png");
    run(
        &saved_dir,
        &saved_rom,
        "3200",
        Some(&screen_input),
        Some(&saved_png),
    );

    assert_ne!(
        png_cmp(&saved_png, &fresh_png),
        "identical",
        "high-score screen from a scored .sav must differ from a fresh one"
    );
}
