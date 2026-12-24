//! M3b/M3 ground truth: the headless screenshot of dmg-acid2 must be
//! pixel-identical to test-roms/reference-dmg.png (the reference picture the
//! test ROM ships), judged by checks/png.py — Pillow, independent of opengb's
//! own PNG writer — never by this project's own parser. Skipped when the
//! reference has not been downloaded (checks/fetch-test-roms.sh); the repo's
//! own ROM roms/dmg-acid2.gb is always present.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

#[test]
fn acid2_screenshot_matches_reference() {
    let root = repo_root();
    let reference = format!("{root}/test-roms/reference-dmg.png");
    if !std::path::Path::new(&reference).exists() {
        eprintln!("skip: {reference} missing — run checks/fetch-test-roms.sh");
        return;
    }
    let rom = format!("{root}/roms/dmg-acid2.gb");
    let shot = std::env::temp_dir().join("opengb-test-ppu-reference.png");
    let _ = std::fs::remove_file(&shot);

    // 600 frames (~10 s at 59.7 fps): dmg-acid2's picture is static once
    // drawn; same count checks/m3.sh uses.
    let out = Command::new(bin())
        .args([
            "--headless",
            "--frames",
            "600",
            "--screenshot",
            shot.to_str().unwrap(),
            &rom,
        ])
        .output()
        .expect("run opengb");
    assert!(
        out.status.success(),
        "opengb failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let cmp = Command::new("python3")
        .args([
            format!("{root}/checks/png.py").as_str(),
            "cmp",
            shot.to_str().unwrap(),
            reference.as_str(),
        ])
        .output()
        .expect("run checks/png.py");
    let stdout = String::from_utf8_lossy(&cmp.stdout).trim().to_string();
    assert!(
        cmp.status.success() && stdout == "identical",
        "screenshot differs from reference-dmg.png: {stdout} \
         (stderr: {})",
        String::from_utf8_lossy(&cmp.stderr).trim()
    );
}
