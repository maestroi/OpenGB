//! M7-move-prereq-1 deterministic headless input replay: `--input PATH`
//! applies `<frame> <0xMASK>` script lines through `Gb::mmu_mut().set_buttons`
//! before the named frame, mask 0 before the first line and held until the
//! next. Ground truth is Pan Docs "Joypad Input" (bit 5 selects the d-pad,
//! pressed reads as 0; Right is bit 0 of the d-pad nibble) exercised by a
//! synthetic ROM built here, plus `checks/png.py` (independent reader) for
//! the repeated-run comparison.

use std::path::PathBuf;
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn repo_root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/..").to_string()
}

fn work_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "opengb-headless-input-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().expect("run opengb")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// `checks/png.py cmp` on two screenshots, returning its stdout. png.py
/// exits 0 for `identical` and 1 for `DIFF`; any other status (e.g. a
/// missing Pillow import) is a broken check, not a picture verdict, so
/// fail here with png.py's stderr instead of letting an empty stdout
/// pass the `!= identical` test or report `left: ""` on the other.
fn png_cmp(a: &std::path::Path, b: &std::path::Path) -> String {
    let cmp = Command::new("python3")
        .arg(format!("{}/checks/png.py", repo_root()))
        .arg("cmp")
        .arg(a)
        .arg(b)
        .output()
        .expect("run checks/png.py");
    let stdout = String::from_utf8_lossy(&cmp.stdout).trim().to_string();
    // A Python traceback also exits 1, like DIFF, so the verdict text
    // itself must be one of the two png.py cmp outputs.
    assert!(
        stdout == "identical" || stdout.starts_with("DIFF"),
        "checks/png.py cmp produced no verdict (exit {:?}): {}",
        cmp.status.code(),
        stderr(&cmp)
    );
    stdout
}

/// ROM ONLY synthetic cart: loop polling the d-pad; Right pressed sets BGP
/// to $E7 (shade 0 -> darkest), otherwise $FC (shade 0 -> lightest). VRAM
/// is all zero, so every pixel is shade 0 and the screenshot is uniform
/// darkest with input, uniform lightest without.
fn joypad_rom() -> Vec<u8> {
    let mut b = vec![0u8; 32 * 1024];
    b[0x100] = 0x00; // NOP
    b[0x101..0x104].copy_from_slice(&[0xC3, 0x50, 0x01]); // JP $0150
                                                          // $0150: LCDC=$91, then JP $0158
    b[0x150..0x154].copy_from_slice(&[0x3E, 0x91, 0xE0, 0x40]);
    b[0x154..0x157].copy_from_slice(&[0xC3, 0x58, 0x01]);
    // $0158 loop: A=$20; LDH ($FF00),A; LDH A,($FF00); BIT 0,A
    b[0x158..0x160].copy_from_slice(&[0x3E, 0x20, 0xE0, 0x00, 0xF0, 0x00, 0xCB, 0x47]);
    // $0160: JR Z,$0166 (pressed); $0162: A=$FC; $0164: JR $0168
    b[0x160..0x166].copy_from_slice(&[0x28, 0x04, 0x3E, 0xFC, 0x18, 0x02]);
    // $0166: A=$E7; $0168: LDH ($FF47),A; $016A: JP $0158
    b[0x166..0x16D].copy_from_slice(&[0x3E, 0xE7, 0xE0, 0x47, 0xC3, 0x58, 0x01]);
    b[0x0134..0x0134 + "INPUT".len()].copy_from_slice(b"INPUT");
    b[0x0148] = 0x00; // 32 KiB ROM, type $00 ROM ONLY
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    b
}

#[test]
fn help_lists_input() {
    let out = run(&["--help"]);
    assert!(out.status.success(), "--help failed: {}", stderr(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("--input"),
        "--help does not list --input:\n{stdout}"
    );
}

#[test]
fn malformed_input_scripts_are_rejected_with_one_line() {
    let dir = work_dir("malformed");
    let rom = format!("{}/roms/dmg-acid2.gb", repo_root());
    for (n, bad) in [
        ("bogus", "bogus\n"),
        ("badhex", "0 0xZZ\n"),
        ("nomask", "0\n"),
        ("toobig", "0 0x100\n"),
        ("negative", "-1 0x10\n"),
        ("extra", "0 0x10 extra\n"),
    ] {
        let script = dir.join(format!("{n}.txt"));
        std::fs::write(&script, bad).unwrap();
        let out = run(&[
            "--headless",
            "--frames",
            "10",
            "--input",
            script.to_str().unwrap(),
            &rom,
        ]);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{n}: malformed script {bad:?} must exit 1, got {:?}",
            out.status
        );
        let err = stderr(&out);
        assert_eq!(
            err.lines().count(),
            1,
            "{n}: exactly one error line, got {err:?}"
        );
        assert!(
            err.contains("--input") && !err.contains("unknown flag"),
            "{n}: error must name --input (not an unknown-flag error), got {err:?}"
        );
    }
}

#[test]
fn input_mask_changes_the_picture() {
    let dir = work_dir("applies");
    let rom = dir.join("joypad.gb");
    std::fs::write(&rom, joypad_rom()).unwrap();
    let script = dir.join("right.txt");
    std::fs::write(&script, "0 0x10\n").unwrap(); // BTN_RIGHT held from frame 0
    let with = dir.join("with.png");
    let without = dir.join("without.png");
    let out = run(&[
        "--headless",
        "--frames",
        "60",
        "--input",
        script.to_str().unwrap(),
        "--screenshot",
        with.to_str().unwrap(),
        rom.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "run with --input failed: {}",
        stderr(&out)
    );
    let out = run(&[
        "--headless",
        "--frames",
        "60",
        "--screenshot",
        without.to_str().unwrap(),
        rom.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "run without --input failed: {}",
        stderr(&out)
    );
    let stdout = png_cmp(&with, &without);
    assert!(
        stdout.starts_with("DIFF"),
        "BTN_RIGHT input must change the picture, png.py said: {stdout}"
    );
}

#[test]
fn repeated_input_run_is_identical_on_tobu() {
    let dir = work_dir("repeat");
    let rom = dir.join("tobu.gb");
    std::fs::copy(format!("{}/roms/tobu.gb", repo_root()), &rom).unwrap();
    let script = dir.join("script.txt");
    std::fs::write(&script, "0 0x10\n60 0x00\n").unwrap();
    let shots = [dir.join("a.png"), dir.join("b.png")];
    for shot in &shots {
        let _ = std::fs::remove_file(dir.join("tobu.sav"));
        let out = run(&[
            "--headless",
            "--frames",
            "120",
            "--input",
            script.to_str().unwrap(),
            "--screenshot",
            shot.to_str().unwrap(),
            rom.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "tobu --input run failed: {}",
            stderr(&out)
        );
    }
    assert_eq!(
        png_cmp(&shots[0], &shots[1]),
        "identical",
        "repeated --input runs must be frame-for-frame identical"
    );
}

#[test]
fn input_without_headless_is_rejected() {
    let dir = work_dir("headless-only");
    let script = dir.join("script.txt");
    std::fs::write(&script, "0 0x10\n").unwrap();
    let out = run(&[
        "--input",
        script.to_str().unwrap(),
        &format!("{}/roms/dmg-acid2.gb", repo_root()),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("--input") && !stderr(&out).contains("unknown flag"));
}
