//! M7a: the committed Tobu Tobu Girl ROM reports `TOBU` /
//! `MBC1+RAM+BATTERY` / 256 KiB, and MBC1 $0147 codes name per
//! Pan Docs "The Cartridge Header" ($01 MBC1, $02 MBC1+RAM,
//! $03 MBC1+RAM+BATTERY). Synthetic headers patched into a real ROM
//! with the header checksum recomputed.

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

#[test]
fn tobu_info() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/tobu.gb");
    let out = info(path);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "title: TOBU",
            "type: MBC1+RAM+BATTERY",
            "rom: 256 KiB",
            "ram: 8 KiB",
            "checksum: ok",
        ]
    );
}

fn make_rom(type_byte: u8, rom_code: u8, ram_code: u8) -> std::path::PathBuf {
    let mut data =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb")).unwrap();
    for b in &mut data[0x0134..0x0144] {
        *b = 0;
    }
    data[0x0134..0x0134 + 8].copy_from_slice(b"MBC1TEST");
    data[0x0143] = 0;
    data[0x0147] = type_byte;
    data[0x0148] = rom_code;
    data[0x0149] = ram_code;
    let mut x = 0u8;
    for &b in &data[0x0134..0x014D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    data[0x014D] = x;
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut p = std::env::temp_dir();
    p.push(format!(
        "opengb-test-{}-info-tobu-{type_byte:02X}-{seq}.gb",
        std::process::id()
    ));
    std::fs::write(&p, &data).unwrap();
    p
}

fn assert_info(type_byte: u8, want_type: &str, want_ram: &str) {
    let path = make_rom(type_byte, 0x03, 0x02);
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
            "title: MBC1TEST",
            &format!("type: {want_type}"),
            "rom: 256 KiB",
            &format!("ram: {want_ram}"),
            "checksum: ok",
        ],
        "${type_byte:02X}"
    );
}

#[test]
fn mbc1_names() {
    assert_info(0x01, "MBC1", "8 KiB");
    assert_info(0x02, "MBC1+RAM", "8 KiB");
    assert_info(0x03, "MBC1+RAM+BATTERY", "8 KiB");
}
