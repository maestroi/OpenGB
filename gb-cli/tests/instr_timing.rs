//! M6 ground truth: Blargg's instr_timing.gb (TIMA/TMA/TAC + per-opcode
//! cycle counts) must report the ROM's own `Passed` over serial at the
//! default headless frames — GOAL "Success looks like" 2. Skipped when the
//! ROM has not been fetched (checks/fetch-test-roms.sh).

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gb-cli")
}

#[test]
fn instr_timing_passes() {
    let rom = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../test-roms/instr_timing/instr_timing.gb"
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
    // The ROM's own failure lines are "[CB] opcode:measured-correct" or
    // "Failed #N" (readme.txt); neither may appear.
    assert!(
        !stdout.contains("Failed"),
        "the ROM reported a failure: {stdout:?}"
    );
    // Exact last line: the ROM's own "Passed" (same string m6.sh greps for).
    let last = stdout.lines().last().unwrap_or("").trim_end();
    assert_eq!(last, "Passed", "final line: {stdout:?}");
}
