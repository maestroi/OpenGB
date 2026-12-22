//! M8: Renegade Rush playable on deterministic `--input` replay.
//! Entry is two Start presses (frames 100 and 600); at frame 700 the
//! control presses no direction while Left (`0x20`) and Right (`0x10`)
//! are held through frame 900 — all three must differ and a repeated
//! control run must be `identical`. Persistence: a 6000-frame entry run
//! writes score bytes into the 8192-byte `.sav`, and the one-Start menu
//! at 900 frames differs between a fresh `.sav` and that scored `.sav`
//! (the menu draws the stored score). Skipped when the download-only
//! ROM is absent.

use std::path::PathBuf;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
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

fn run(rom: &std::path::Path, frames: &str, input: Option<&str>, shot: Option<&std::path::Path>) {
    let mut cmd = Command::new(bin());
    cmd.args(["--headless", "--frames", frames]);
    if let Some(input) = input {
        cmd.arg("--input").arg(input);
    }
    if let Some(shot) = shot {
        cmd.arg("--screenshot").arg(shot.to_str().unwrap());
    }
    cmd.arg(rom.to_str().unwrap());
    let out = cmd.output().expect("run opengb");
    assert!(out.status.success(), "opengb run failed: {}", stderr(&out));
}

#[test]
fn move_and_save_survive_restart() {
    let src = format!("{}/test-roms/RenegadeRush.gb", repo_root());
    if !std::path::Path::new(&src).exists() {
        eprintln!("skip: {src} missing — download-only ROM");
        return;
    }
    let dir: PathBuf = std::env::temp_dir().join(format!("opengb-renegade-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let root = repo_root();
    let fresh_rom = dir.join("fresh.gb");
    let saved_rom = dir.join("saved.gb");
    std::fs::copy(&src, &fresh_rom).unwrap();
    std::fs::copy(&src, &saved_rom).unwrap();
    let (ctl, ctl2, left, right) = (
        dir.join("ctl.png"),
        dir.join("ctl2.png"),
        dir.join("left.png"),
        dir.join("right.png"),
    );
    // Move leg on the fresh copy (each run re-writes fresh.sav).
    run(
        &fresh_rom,
        "900",
        Some(&format!("{root}/checks/renegade-move-none.input")),
        Some(&ctl),
    );
    run(
        &fresh_rom,
        "900",
        Some(&format!("{root}/checks/renegade-move-none.input")),
        Some(&ctl2),
    );
    run(
        &fresh_rom,
        "900",
        Some(&format!("{root}/checks/renegade-move-left.input")),
        Some(&left),
    );
    run(
        &fresh_rom,
        "900",
        Some(&format!("{root}/checks/renegade-move-right.input")),
        Some(&right),
    );
    assert_eq!(
        png_cmp(&ctl, &ctl2),
        "identical",
        "control replay must be deterministic"
    );
    assert_ne!(
        png_cmp(&ctl, &left),
        "identical",
        "Left must move away from the control"
    );
    assert_ne!(
        png_cmp(&ctl, &right),
        "identical",
        "Right must move away from the control"
    );
    assert_ne!(
        png_cmp(&left, &right),
        "identical",
        "Left and Right must land in different places"
    );

    // Persistence leg: fresh init .sav vs a 6000-frame gameplay .sav.
    let _ = std::fs::remove_file(dir.join("fresh.sav"));
    run(&fresh_rom, "120", None, None);
    let fresh_sav = std::fs::read(dir.join("fresh.sav")).unwrap();
    assert_eq!(fresh_sav.len(), 8192, "fresh .sav must be 8192 bytes");
    let _ = std::fs::remove_file(dir.join("saved.sav"));
    run(
        &saved_rom,
        "6000",
        Some(&format!("{root}/checks/renegade-move-none.input")),
        None,
    );
    let scored_sav = std::fs::read(dir.join("saved.sav")).unwrap();
    assert_eq!(scored_sav.len(), 8192, "scored .sav must be 8192 bytes");
    assert_ne!(
        scored_sav, fresh_sav,
        "gameplay must write score bytes into the .sav"
    );

    // Restart: the one-Start menu draws the stored score only from the
    // scored .sav.
    let (fresh_menu, saved_menu) = (dir.join("fresh-menu.png"), dir.join("saved-menu.png"));
    let _ = std::fs::remove_file(dir.join("fresh.sav"));
    run(
        &fresh_rom,
        "900",
        Some(&format!("{root}/checks/renegade-menu.input")),
        Some(&fresh_menu),
    );
    std::fs::write(dir.join("saved.sav"), &scored_sav).unwrap();
    run(
        &saved_rom,
        "900",
        Some(&format!("{root}/checks/renegade-menu.input")),
        Some(&saved_menu),
    );
    assert_ne!(
        png_cmp(&saved_menu, &fresh_menu),
        "identical",
        "saved score must be shown on the menu after restart"
    );
}
