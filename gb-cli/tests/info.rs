//! M2: `--info ROM` prints the cartridge header (title $0134–$0143, type by
//! name, ROM/RAM sizes, header-checksum validity) and exits 0; a missing file,
//! a too-small file or an unsupported type each print one line and exit 1.
//!
//! Expected values are dumped independently from the ROM headers (Pan Docs
//! "The Cartridge Header" layout, GOAL.md type table) — never from gb-cli's
//! own output.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gb-cli")
}

fn rom(rel: &str) -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../").to_string() + rel
}

fn info(path: &str) -> std::process::Output {
    Command::new(bin())
        .args(["--info", path])
        .output()
        .expect("run gb-cli")
}

/// One line per field, exact values dumped from the ROM header bytes.
#[test]
fn info_prints_acid2_header() {
    let out = info(&rom("roms/dmg-acid2.gb"));
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "title: DMG-ACID2",
            "type: ROM ONLY",
            "rom: 32 KiB",
            "ram: 0 KiB",
            "checksum: ok",
        ]
    );
}

/// $0143 = $80 (colour flag): title is $0134–$0142, still ROM ONLY.
#[test]
fn info_prints_libbet_header() {
    let out = info(&rom("roms/libbet.gb"));
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "title: LIBBET",
            "type: ROM ONLY",
            "rom: 32 KiB",
            "ram: 0 KiB",
            "checksum: ok",
        ]
    );
}

/// Blargg ROM (fetched by checks/fetch-test-roms.sh; skipped when absent):
/// MBC1, $0148 code $01 = 64 KiB.
#[test]
fn info_prints_cpu_instrs_header() {
    let path = rom("test-roms/cpu_instrs/cpu_instrs.gb");
    if !std::path::Path::new(&path).exists() {
        eprintln!("skipping: run ./checks/fetch-test-roms.sh first");
        return;
    }
    let out = info(&path);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "title: CPU_INSTRS",
            "type: MBC1",
            "rom: 64 KiB",
            "ram: 0 KiB",
            "checksum: ok",
        ]
    );
}

/// Bad inputs: one line total (stdout+stderr), exit 1, never a panic.
fn assert_bad(out: std::process::Output, what: &str) {
    assert_eq!(out.status.code(), Some(1), "{what}: not exit 1");
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        all.lines().count() <= 1,
        "{what}: more than one line: {all:?}"
    );
    assert!(!all.to_lowercase().contains("panic"), "{what}: panic");
}

#[test]
fn info_missing_file_is_one_line_exit_1() {
    assert_bad(info("/nonexistent/no-such-rom.gb"), "missing file");
}

#[test]
fn info_too_small_file_is_one_line_exit_1() {
    let mut p = std::env::temp_dir();
    p.push(format!("gb-cli-test-{}-info-tiny.gb", std::process::id()));
    std::fs::write(&p, [0u8; 100]).unwrap();
    let out = info(p.to_str().unwrap());
    let _ = std::fs::remove_file(&p);
    assert_bad(out, "too small");
}

#[test]
fn info_unsupported_type_is_one_line_exit_1() {
    // acid2 with $0147 = $08 (ROM+RAM): a type gb-cli does not support (GOAL).
    let mut data = std::fs::read(rom("roms/dmg-acid2.gb")).unwrap();
    data[0x147] = 0x08;
    let mut p = std::env::temp_dir();
    p.push(format!(
        "gb-cli-test-{}-info-badtype.gb",
        std::process::id()
    ));
    std::fs::write(&p, &data).unwrap();
    let out = info(p.to_str().unwrap());
    let _ = std::fs::remove_file(&p);
    assert_bad(out, "unsupported type");
}
