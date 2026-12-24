//! M3a: `--info` names MBC3 battery types for $0147 codes $0F/$10/$13,
//! and a headless run of an MBC3 ROM exits without panic.
//!
//! Names follow checks/acceptance-m3.sh (the M3 gate, which re-runs the
//! same legs): $0F and $13 are `MBC3+RAM+BATTERY`, $10 is `MBC3+RAM`
//! (the Pan Docs `MBC3+TIMER...` wording is dropped; the battery/TIMER
//! distinction is not in this project's names). $11/$12 keep the Pan
//! Docs names `MBC3` / `MBC3+RAM`. Synthetic headers are patched into
//! a real ROM image with the header checksum recomputed, so the full
//! `--info` output is asserted line for line.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn info(path: &str) -> std::process::Output {
    Command::new(bin())
        .args(["--info", path])
        .output()
        .expect("run opengb")
}

fn make_rom(type_byte: u8, rom_code: u8, ram_code: u8) -> std::path::PathBuf {
    let mut data =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap();
    for b in &mut data[0x0134..0x0144] {
        *b = 0;
    }
    data[0x0134..0x0134 + 8].copy_from_slice(b"MBC3TEST");
    data[0x0143] = 0;
    data[0x0147] = type_byte;
    data[0x0148] = rom_code;
    data[0x0149] = ram_code;
    let mut x = 0u8;
    for &b in &data[0x0134..0x014D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    data[0x014D] = x;
    // Unique per call: tests run in parallel and share one PID.
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut p = std::env::temp_dir();
    p.push(format!(
        "opengb-test-{}-info-mbc3-{type_byte:02X}-{seq}.gb",
        std::process::id()
    ));
    std::fs::write(&p, &data).unwrap();
    p
}

fn assert_info(
    type_byte: u8,
    rom_code: u8,
    ram_code: u8,
    want_type: &str,
    want_rom: &str,
    want_ram: &str,
) {
    let path = make_rom(type_byte, rom_code, ram_code);
    let out = info(path.to_str().unwrap());
    let _ = std::fs::remove_file(&path);
    assert!(
        out.status.success(),
        "${type_byte:02X}: stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "title: MBC3TEST",
            &format!("type: {want_type}"),
            &format!("rom: {want_rom}"),
            &format!("ram: {want_ram}"),
            "checksum: ok",
        ],
        "${type_byte:02X}"
    );
}

#[test]
fn mbc3_timer_battery_0f() {
    assert_info(0x0F, 0x00, 0x03, "MBC3+RAM+BATTERY", "32 KiB", "32 KiB");
}

#[test]
fn mbc3_timer_ram_battery_10() {
    assert_info(0x10, 0x00, 0x03, "MBC3+RAM", "32 KiB", "32 KiB");
}

#[test]
fn mbc3_ram_battery_13() {
    assert_info(0x13, 0x00, 0x03, "MBC3+RAM+BATTERY", "32 KiB", "32 KiB");
}

#[test]
fn mbc3_plain_11_and_ram_12() {
    assert_info(0x11, 0x01, 0x00, "MBC3", "64 KiB", "0 KiB");
    assert_info(0x12, 0x01, 0x02, "MBC3+RAM", "64 KiB", "8 KiB");
}

#[test]
fn headless_mbc3_run_exits_without_panic() {
    for type_byte in [0x0Fu8, 0x10, 0x13] {
        let path = make_rom(type_byte, 0x00, 0x03);
        let out = Command::new(bin())
            .args(["--headless", "--frames", "60", path.to_str().unwrap()])
            .output()
            .expect("run opengb headless");
        let _ = std::fs::remove_file(&path);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "${type_byte:02X}: stderr: {stderr}");
        assert!(
            !stderr.contains("panic"),
            "${type_byte:02X}: panic in stderr: {stderr}"
        );
    }
}
