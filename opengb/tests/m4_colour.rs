//! M4 ground truth: `--screenshot` writes a colour PNG for a colour game
//! and the same grey PNG as before for a grey one (GOAL.md "Conventions").
//! The PNG colour type is read straight from the IHDR (byte 17 of the file:
//! 0 = greyscale, 2 = truecolour) — the PNG spec, not opengb's own encoder.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn screenshot_colour_type(rom: &str, out: &str) -> u8 {
    let _ = std::fs::remove_file(out);
    let status = Command::new(bin())
        .args(["--headless", "--frames", "300", "--screenshot", out, rom])
        .status()
        .expect("run opengb");
    assert!(status.success(), "{rom}: exit status {status}");
    let png = std::fs::read(out).expect("screenshot written");
    assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n", "PNG magic");
    assert_eq!(&png[12..16], b"IHDR", "first chunk is IHDR");
    // IHDR layout: width(4) height(4) bit depth(1) then colour type(1):
    // 8 sig + 4 len + 4 "IHDR" + 4 + 4 + 1 = 25.
    png[25]
}

#[test]
fn colour_game_screenshot_is_rgb() {
    let root = repo_root();
    let rom = format!("{root}/roms/cgb-acid2.gbc");
    if !std::path::Path::new(&rom).exists() {
        eprintln!("skip: {rom} missing");
        return;
    }
    let out = std::env::temp_dir().join("opengb-test-m4-colour.png");
    assert_eq!(
        screenshot_colour_type(&rom, out.to_str().unwrap()),
        2,
        "a colour game's screenshot must be a truecolour PNG"
    );
}

#[test]
fn grey_game_screenshot_stays_greyscale() {
    let root = repo_root();
    let rom = format!("{root}/roms/dmg-acid2.gb");
    let out = std::env::temp_dir().join("opengb-test-m4-grey.png");
    assert_eq!(
        screenshot_colour_type(&rom, out.to_str().unwrap()),
        0,
        "a grey game's screenshot stays the greyscale PNG"
    );
}
