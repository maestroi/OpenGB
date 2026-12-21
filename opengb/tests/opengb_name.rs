//! M1a rename: the binary, crate and every user-facing name is `opengb`,
//! not the previous goal's `gb-cli`. Expected values come from GOAL.md
//! ("The command is now `opengb` ... `gb-cli` is not kept as a second
//! name"), not from the program under test.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Locate the built binary by walking up from the test executable
/// (target/debug/deps/<test> -> target/debug/<bin>). Deliberately does not
/// use CARGO_BIN_EXE_* so the test fails as an assertion, not a compile
/// error, while the binary is still named `gb-cli`.
fn bin() -> PathBuf {
    let mut dir = std::env::current_exe()
        .expect("test executable path")
        .parent()
        .map(Path::to_path_buf)
        .expect("test executable has a parent");
    for _ in 0..6 {
        let candidate = dir.join("opengb");
        if candidate.is_file() {
            return candidate;
        }
        dir = dir
            .parent()
            .expect("walk up from test executable")
            .to_path_buf();
    }
    panic!(
        "no `opengb` binary found walking up from {:?}",
        std::env::current_exe()
    );
}

#[test]
fn version_is_opengb_with_the_manifest_version() {
    let out = Command::new(bin())
        .arg("--version")
        .output()
        .expect("run opengb");
    assert!(out.status.success(), "--version exited {:?}", out.status);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.starts_with("opengb "),
        "--version must start with 'opengb ': {stdout}"
    );
    assert!(
        stdout.contains(env!("CARGO_PKG_VERSION")),
        "--version must print the manifest version: {stdout}"
    );
    assert!(
        !stdout.contains("gb-cli"),
        "--version still says gb-cli: {stdout}"
    );
}

#[test]
fn help_and_errors_use_opengb() {
    let help = Command::new(bin())
        .arg("--help")
        .output()
        .expect("run opengb");
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("usage: opengb"), "--help usage line: {help}");
    assert!(
        !help.contains("gb-cli"),
        "--help still says gb-cli:\n{help}"
    );

    let no_rom = Command::new(bin()).output().expect("run opengb");
    assert!(!no_rom.status.success(), "no-args must fail");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&no_rom.stdout),
        String::from_utf8_lossy(&no_rom.stderr)
    );
    assert!(
        text.contains("opengb: no ROM given") && text.contains("`opengb --help`"),
        "no-args error must be opengb-branded and point at usage: {text}"
    );
    assert!(
        !text.contains("gb-cli"),
        "no-args error still says gb-cli: {text}"
    );

    let bad_flag = Command::new(bin())
        .arg("--bogus")
        .output()
        .expect("run opengb");
    assert!(!bad_flag.status.success(), "unknown flag must fail");
    let err = String::from_utf8_lossy(&bad_flag.stderr);
    assert!(
        err.starts_with("opengb: unknown flag --bogus"),
        "error prefix must be opengb:: {err}"
    );
    assert!(!err.contains("gb-cli"), "error still says gb-cli: {err}");
}
