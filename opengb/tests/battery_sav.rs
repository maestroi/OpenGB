//! M5: battery saves survive restart. A header-patched ROM (type
//! $03 MBC1+RAM+BATTERY, $0149=$03 = 32 KiB) whose entry point enables
//! RAM, writes $42 to $A000 and loops: `--headless` must write a
//! 32768-byte `<rom>.sav` beside the ROM containing $42 at byte 0.
//! A second ROM variant reads $A000 and sends it over the serial port,
//! proving the first run's file is loaded on restart. A wrong-size
//! `.sav` gives exactly one warning line on stderr and a fresh run; a
//! non-battery ROM writes no `.sav`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn scratch() -> PathBuf {
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("opengb-battery-{}-{seq}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn checksum(data: &mut [u8]) {
    let mut x = 0u8;
    for &b in &data[0x0134..0x014D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    data[0x014D] = x;
}

/// Battery ROM writing $42 to $A000 once, then looping.
fn writer_rom(dir: &Path) -> PathBuf {
    let mut data =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap();
    data[0x0147] = 0x03; // MBC1+RAM+BATTERY
    data[0x0149] = 0x03; // 32 KiB RAM
                         // $0100: LD A,$0A; LD ($0000),A; LD A,$42; LD ($A000),A; JR -2
    data[0x100..0x10C].copy_from_slice(&[
        0x3E, 0x0A, 0xEA, 0x00, 0x00, 0x3E, 0x42, 0xEA, 0x00, 0xA0, 0x18, 0xFE,
    ]);
    checksum(&mut data);
    let p = dir.join("writer.gb");
    std::fs::write(&p, &data).unwrap();
    p
}

/// Battery ROM reading $A000 and sending it over the serial port.
fn reader_rom(dir: &Path) -> PathBuf {
    let mut data =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap();
    data[0x0147] = 0x03;
    data[0x0149] = 0x03;
    // $0100: LD A,$0A; LD ($0000),A; LD A,($A000); LD ($FF01),A;
    //        LD A,$81; LD ($FF00),A; JR -2
    data[0x100..0x112].copy_from_slice(&[
        0x3E, 0x0A, 0xEA, 0x00, 0x00, 0xFA, 0x00, 0xA0, 0xEA, 0x01, 0xFF, 0x3E, 0x81, 0xEA, 0x02,
        0xFF, 0x18, 0xFE,
    ]);
    checksum(&mut data);
    let p = dir.join("reader.gb");
    std::fs::write(&p, &data).unwrap();
    p
}

fn headless(rom: &Path, extra: &[&str]) -> std::process::Output {
    let mut args: Vec<&str> = vec!["--headless", "--frames", "30"];
    args.extend_from_slice(extra);
    args.push(rom.to_str().unwrap());
    Command::new(bin())
        .args(&args)
        .output()
        .expect("run opengb")
}

#[test]
fn headless_writes_sav_and_restart_loads_it() {
    let dir = scratch();
    let writer = writer_rom(&dir);
    let out = headless(&writer, &[]);
    assert!(
        out.status.success(),
        "writer run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let sav = dir.join("writer.sav");
    let saved = std::fs::read(&sav).expect(".sav written beside the ROM");
    assert_eq!(saved.len(), 32768, "$0149=$03 is 32 KiB");
    assert_eq!(saved[0], 0x42, "byte-for-byte RAM image");

    // Restart with the reader: it must see the $42 the writer saved.
    // The reader writes no RAM, so its own .sav is the same image.
    let reader = reader_rom(&dir);
    // Copy the writer's save to the reader's name so the restart
    // loads it (each ROM has its own .sav beside it).
    std::fs::copy(&sav, dir.join("reader.sav")).unwrap();
    let out = headless(&reader, &["--serial"]);
    assert!(
        out.status.success(),
        "reader run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.contains(&0x42),
        "reader did not serialise the saved $42: {:?}",
        out.stdout
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wrong_size_sav_warns_once_and_runs_fresh() {
    let dir = scratch();
    let writer = writer_rom(&dir);
    std::fs::write(dir.join("writer.sav"), vec![0u8; 100]).unwrap();
    let out = headless(&writer, &[]);
    assert!(
        out.status.success(),
        "wrong-size .sav run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<&str> = stderr.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(
        lines.len(),
        1,
        "want exactly one warning line, got: {stderr}"
    );
    assert!(
        lines[0].to_ascii_lowercase().contains("sav"),
        "warning must mention the .sav: {}",
        lines[0]
    );
    assert!(!stderr.contains("panic"), "no panic on wrong-size .sav");
    // Fresh run rewrote the file at the correct size with the new byte.
    let saved = std::fs::read(dir.join("writer.sav")).unwrap();
    assert_eq!(saved.len(), 32768);
    assert_eq!(saved[0], 0x42);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn non_battery_rom_writes_no_sav() {
    let dir = scratch();
    let plain = dir.join("plain.gb");
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb"),
        &plain,
    )
    .unwrap();
    let out = headless(&plain, &[]);
    assert!(out.status.success());
    assert!(
        !dir.join("plain.sav").exists(),
        "ROM ONLY must not write a .sav"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
