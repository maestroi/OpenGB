//! M5 ground truth: the all-in-one cpu_instrs.gb (MBC1, all 11 tests in one
//! ROM) run with the DEFAULT headless frames — GOAL "Success looks like" 1
//! uses `gb-cli --headless --serial` with no --frames — must print every
//! test's `NN:ok` marker and end with the ROM's own `Passed all tests`
//! (`strings` on the ROM contains that exact string; not this project's
//! output). Skipped when the ROM has not been fetched
//! (checks/fetch-test-roms.sh).

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gb-cli")
}

#[test]
fn all_in_one_passes_with_default_frames() {
    let rom = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../test-roms/cpu_instrs/cpu_instrs.gb"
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
    // Every test's marker. The ROM prints all 11 on one line
    // ("01:ok  02:ok ... 11:ok"), so check each marker's presence, not lines.
    for n in 1..=11u8 {
        let marker = format!("{n:02}:ok");
        assert!(
            stdout.contains(&marker),
            "missing the ROM's '{marker}' marker, got: {stdout:?}"
        );
    }
    assert!(
        !stdout.contains("Failed"),
        "the ROM reported a failure: {stdout:?}"
    );
    // Exact last line: the ROM's own "Passed all tests" (looked up by running
    // it, per GOAL; the string is present in the ROM per `strings`).
    let last = stdout.lines().last().unwrap_or("").trim_end();
    assert_eq!(last, "Passed all tests", "final line: {stdout:?}");
}
