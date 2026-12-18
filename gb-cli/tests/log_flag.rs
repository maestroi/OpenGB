//! M7a ground truth: `--log FILE` writes Gameboy Doctor lines — one per
//! executed instruction, before it runs, `A:.. F:.. B:.. C:.. D:.. E:..
//! H:.. L:.. SP:.. PC:.. PCMEM:..,..,..,..` (GOAL.md "Gameboy Doctor" facts)
//! — and LY ($FF44) reads $90 in log mode only.
//!
//! Expected values come from GOAL.md, not this program's output: the first
//! line's registers are the documented post-boot DMG state (Pan Docs "Power
//! Up Sequence" via GOAL "Facts about the target") and its PCMEM is dumped
//! independently from the ROM file; the LY byte is $90 per GOAL's log-mode
//! rule, and the no-log control proves the rule is log-mode-only.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gb-cli")
}

/// Every line must be exactly the documented Gameboy Doctor shape.
fn assert_doctor_shape(line: &str, n: usize) {
    let fields: Vec<&str> = line.split(' ').collect();
    let expect = [
        "A:", "F:", "B:", "C:", "D:", "E:", "H:", "L:", "SP:", "PC:", "PCMEM:",
    ];
    assert_eq!(
        fields.len(),
        expect.len(),
        "line {n}: {line:?} must have 11 space-separated fields"
    );
    for (i, (f, name)) in fields.iter().zip(&expect).enumerate() {
        assert!(
            f.starts_with(name),
            "line {n}: field {i} {f:?} is not {name}.."
        );
    }
    let hex = |s: &str| {
        assert!(
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase()),
            "line {n}: {s:?} is not uppercase hex"
        );
    };
    for (i, f) in fields.iter().enumerate() {
        let v = &f[expect[i].len()..];
        match i {
            8 => {
                assert_eq!(v.len(), 4, "line {n}: SP must be 4 hex digits");
                hex(v);
            }
            9 => {
                assert_eq!(v.len(), 4, "line {n}: PC must be 4 hex digits");
                hex(v);
            }
            10 => {
                let bytes: Vec<&str> = v.split(',').collect();
                assert_eq!(bytes.len(), 4, "line {n}: PCMEM must be 4 comma bytes");
                for b in bytes {
                    assert_eq!(b.len(), 2, "line {n}: PCMEM byte {b:?}");
                    hex(b);
                }
            }
            _ => {
                assert_eq!(v.len(), 2, "line {n}: {f:?} must be 2 hex digits");
                hex(v);
            }
        }
    }
}

#[test]
fn first_line_is_documented_post_boot_state() {
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb");
    let log = std::env::temp_dir().join("gb-cli-log-flag-first.log");
    let out = Command::new(bin())
        .args(["--headless", "--frames", "2", "--log"])
        .arg(&log)
        .arg(rom)
        .output()
        .expect("run gb-cli");
    assert!(
        out.status.success(),
        "gb-cli failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // PCMEM ground truth: the 4 bytes at $0100 read straight from the ROM.
    let bytes = std::fs::read(rom).expect("read rom");
    let pcmem = format!(
        "{:02X},{:02X},{:02X},{:02X}",
        bytes[0x100], bytes[0x101], bytes[0x102], bytes[0x103]
    );
    let expect = format!("A:01 F:B0 B:00 C:13 D:00 E:D8 H:01 L:4D SP:FFFE PC:0100 PCMEM:{pcmem}");
    let text = std::fs::read_to_string(&log).unwrap_or_else(|e| panic!("no log: {e}"));
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_else(|| panic!("log is empty"));
    assert_eq!(first, expect, "first executed instruction's line");
    assert!(
        lines.count() > 100,
        "2 frames of dmg-acid2 must log far more than one line"
    );
    for (n, line) in text.lines().enumerate() {
        assert_doctor_shape(line, n + 1);
    }
}

/// Hand-assembled probe ROM (no boot ROM needed): reads $FF44 and sends it
/// over the link cable, then loops. GOAL: "Its logs assume LY ($FF44) always
/// reads $90: in `--log` mode only, LY reads $90."
fn probe_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 32 * 1024];
    let code: &[u8] = &[
        0xFA, 0x44, 0xFF, // LD A,[$FF44]   (LY)
        0x21, 0x01, 0xFF, // LD HL,$FF01
        0x77, // LD [HL],A      (SB)
        0x3E, 0x81, // LD A,$81
        0x21, 0x02, 0xFF, // LD HL,$FF02
        0x77, // LD [HL],A      (SC $81 → byte sent)
        0x18, 0xFE, // JR $-2 (loop)
    ];
    rom[0x100..0x100 + code.len()].copy_from_slice(code);
    // Header: ROM ONLY, title, and the documented $014D checksum over
    // $0134–$014C (x = x - byte - 1 per byte, GOAL "Cartridges").
    rom[0x147] = 0x00;
    rom[0x134..0x13C].copy_from_slice(b"LOGPROBE");
    let mut x = 0u8;
    for b in &rom[0x134..=0x14C] {
        x = x.wrapping_sub(*b).wrapping_sub(1);
    }
    rom[0x14D] = x;
    rom
}

#[test]
fn ly_reads_90_in_log_mode_only() {
    let dir = std::env::temp_dir();
    let rom = dir.join("gb-cli-log-flag-probe.gb");
    std::fs::write(&rom, probe_rom()).expect("write probe rom");
    let log = dir.join("gb-cli-log-flag-probe.log");
    // Log mode: LY reads $90, so the link cable carries $90.
    let out = Command::new(bin())
        .args(["--headless", "--frames", "2", "--serial", "--log"])
        .arg(&log)
        .arg(&rom)
        .output()
        .expect("run gb-cli");
    assert!(
        out.status.success(),
        "gb-cli failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.stdout,
        vec![0x90],
        "log mode: LY must read $90 (GOAL's Gameboy Doctor rule)"
    );
    let text = std::fs::read_to_string(&log).expect("log file");
    assert!(text.lines().count() > 0, "log mode still logs instructions");
    // Control: without --log the same probe reads the real LY, not $90 —
    // the rule is log-mode-only.
    let out = Command::new(bin())
        .args(["--headless", "--frames", "2", "--serial"])
        .arg(&rom)
        .output()
        .expect("run gb-cli");
    assert!(out.status.success());
    assert_ne!(
        out.stdout,
        vec![0x90],
        "without --log, LY must NOT read $90 (log mode only)"
    );
}
