//! Tobu input timing: the game's `enterLogos` never polls the joypad and
//! its first poll is `enterIntro`'s `CLICKED(J_START)`, landing at frame
//! 709 in this build (wiki: Tobu Tobu Girl). A Start press held 400–750
//! therefore takes effect (intro -> title), and a press at 1600–1700 on
//! the drawn title also takes effect; both screenshots must differ from
//! a no-`--input` run at the same frame count. A press released at 700
//! (before the first poll) is the old, false-premise window and must
//! *not* be used. Runs use a ROM copy in a temp dir with no `.sav`
//! carried between runs, so nothing lands in `roms/`. Judged with the
//! independent `checks/png.py` reader, not this project's parser.

use std::path::PathBuf;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn work_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opengb-tobu-input-timing-{}", std::process::id()));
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

/// Run one headless screenshot on the copied ROM, with no `.sav`
/// carried over. `input` is a committed `checks/*.input` script, if any.
fn shoot(
    dir: &std::path::Path,
    rom: &std::path::Path,
    frames: &str,
    input: Option<&str>,
    shot: &std::path::Path,
) {
    let _ = std::fs::remove_file(dir.join("tobu.sav"));
    let mut args: Vec<String> = vec!["--headless".into(), "--frames".into(), frames.into()];
    if let Some(name) = input {
        args.extend(["--input".into(), format!("{}/checks/{name}", repo_root())]);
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
fn input_takes_effect_as_soon_as_the_game_polls() {
    let dir = work_dir();
    let rom = dir.join("tobu.gb");
    std::fs::copy(format!("{}/roms/tobu.gb", repo_root()), &rom).unwrap();

    // Intro leg: held 400–750, past the first poll at frame 709.
    let (intro, no_input_1000) = (dir.join("intro.png"), dir.join("no-input-1000.png"));
    shoot(&dir, &rom, "1000", Some("tobu-input-intro.input"), &intro);
    shoot(&dir, &rom, "1000", None, &no_input_1000);
    assert_ne!(
        png_cmp(&intro, &no_input_1000),
        "identical",
        "Start held 400-750 (past first poll at 709) must differ from no-input"
    );

    // Title leg: pressed 1600–1700 on the drawn title.
    let (title, no_input_2000) = (dir.join("title.png"), dir.join("no-input-2000.png"));
    shoot(&dir, &rom, "2000", Some("tobu-input-title.input"), &title);
    shoot(&dir, &rom, "2000", None, &no_input_2000);
    assert_ne!(
        png_cmp(&title, &no_input_2000),
        "identical",
        "Start pressed 1600-1700 on the drawn title must differ from no-input"
    );
}
