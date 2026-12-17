//! M5a ground truth: Blargg's first individual CPU test `01-special` must
//! print `Passed` over the serial port (GOAL.md: `--serial` prints every
//! byte the game sends to the link cable). The expected string is the ROM's
//! own — `strings test-roms/.../01-special.gb` contains "Passed" and
//! "Failed" — not this project's output. Skipped when the ROM has not been
//! fetched (checks/fetch-test-roms.sh).

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gb-cli")
}

#[test]
fn special_passes_over_serial() {
    let rom = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../test-roms/cpu_instrs/individual/01-special.gb"
    );
    if !std::path::Path::new(rom).exists() {
        eprintln!("skip: {rom} missing — run checks/fetch-test-roms.sh");
        return;
    }
    let out = Command::new(bin())
        .args(["--headless", "--serial", rom])
        .output()
        .expect("run gb-cli");
    assert!(
        out.status.success(),
        "gb-cli failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        stdout.contains("Passed"),
        "expected the ROM's 'Passed' over serial, got: {stdout:?}"
    );
    assert!(
        !stdout.contains("Failed"),
        "the ROM reported a failure: {stdout:?}"
    );
}
