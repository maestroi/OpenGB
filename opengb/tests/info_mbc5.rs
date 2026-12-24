//! M2a: `--info` names MBC5 cartridge types by name for $0147 codes
//! $19/$1A/$1B/$1C/$1D/$1E (Pan Docs "The Cartridge Header", verified
//! against .git/openloop-ref/The_Cartridge_Header.html): MBC5,
//! MBC5+RAM, MBC5+RAM+BATTERY, MBC5+RUMBLE, MBC5+RUMBLE+RAM,
//! MBC5+RUMBLE+RAM+BATTERY. Synthetic headers patched into a real ROM
//! image with the header checksum recomputed, so the full `--info`
//! output is asserted line for line.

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
    data[0x0134..0x0134 + 8].copy_from_slice(b"MBC5TEST");
    data[0x0143] = 0;
    data[0x0147] = type_byte;
    data[0x0148] = rom_code;
    data[0x0149] = ram_code;
    let mut x = 0u8;
    for &b in &data[0x0134..0x014D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    data[0x014D] = x;
    let mut p = std::env::temp_dir();
    p.push(format!(
        "opengb-test-{}-info-mbc5-{type_byte:02X}.gb",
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
        "$ {type_byte:02X}: stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "title: MBC5TEST",
            &format!("type: {want_type}"),
            &format!("rom: {want_rom}"),
            &format!("ram: {want_ram}"),
            "checksum: ok",
        ],
        "${type_byte:02X}"
    );
}

#[test]
fn mbc5_plain() {
    assert_info(0x19, 0x05, 0x00, "MBC5", "1024 KiB", "0 KiB");
}

#[test]
fn mbc5_ram() {
    assert_info(0x1A, 0x01, 0x02, "MBC5+RAM", "64 KiB", "8 KiB");
}

#[test]
fn mbc5_ram_battery() {
    assert_info(0x1B, 0x02, 0x03, "MBC5+RAM+BATTERY", "128 KiB", "32 KiB");
}

#[test]
fn mbc5_rumble() {
    assert_info(0x1C, 0x01, 0x00, "MBC5+RUMBLE", "64 KiB", "0 KiB");
}

#[test]
fn mbc5_rumble_ram() {
    assert_info(0x1D, 0x01, 0x02, "MBC5+RUMBLE+RAM", "64 KiB", "8 KiB");
}

#[test]
fn mbc5_rumble_ram_battery() {
    // Renegade Rush shape: 64 KiB ROM, 8 KiB RAM.
    assert_info(
        0x1E,
        0x01,
        0x02,
        "MBC5+RUMBLE+RAM+BATTERY",
        "64 KiB",
        "8 KiB",
    );
}
