//! CLI end-to-end tests (M3a): the real binary, real ROM, PNG read back byte
//! by byte per the PNG spec (independent of opengb's own writer).

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn acid2() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb").to_string()
}

fn tmp_png(name: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("opengb-test-{}-{}.png", std::process::id(), name));
    p
}

#[test]
fn headless_saves_160x144_png() {
    let path = tmp_png("ok");
    let _ = std::fs::remove_file(&path);
    let out = Command::new(bin())
        .args([
            "--headless",
            "--frames",
            "3",
            "--screenshot",
            path.to_str().unwrap(),
            &acid2(),
        ])
        .output()
        .expect("run opengb");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&path).expect("screenshot written");
    assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10], "not a PNG");
    // IHDR: width/height big-endian at offsets 16/20.
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    assert_eq!((w, h), (160, 144));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn missing_rom_exits_1_without_panicking() {
    let out = Command::new(bin())
        .args(["--headless", "/nonexistent/no-such-rom.gb"])
        .output()
        .expect("run opengb");
    assert_eq!(out.status.code(), Some(1));
    assert!(!out.stderr.is_empty(), "no error line printed");
}

#[test]
fn truncated_rom_exits_1_without_panicking() {
    let mut p = std::env::temp_dir();
    p.push(format!("opengb-test-{}-trunc.gb", std::process::id()));
    std::fs::write(&p, [0u8; 100]).unwrap();
    let out = Command::new(bin())
        .args(["--headless", p.to_str().unwrap()])
        .output()
        .expect("run opengb");
    let _ = std::fs::remove_file(&p);
    assert_eq!(out.status.code(), Some(1));
    assert!(!out.stderr.is_empty());
}
