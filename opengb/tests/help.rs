//! M9: `--help` prints usage and exits 0 (the first probe a person tries);
//! running with no ROM at all points at that usage instead of a bare
//! "no ROM given". Expected flags/keys are the ones GOAL.md documents —
//! never opengb's own output.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

#[test]
fn help_exits_zero_and_lists_the_documented_flags() {
    let out = Command::new(bin())
        .arg("--help")
        .output()
        .expect("run opengb");
    assert!(
        out.status.success(),
        "--help exited with {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    // GOAL.md "How a person uses it": every flag a person is told about.
    for flag in [
        "--info",
        "--headless",
        "--frames",
        "--screenshot",
        "--serial",
        "--log",
    ] {
        assert!(
            stdout.contains(flag),
            "usage does not mention {flag}:\n{stdout}"
        );
    }
    // The key map is part of "how a person uses it" too.
    assert!(
        stdout.contains("Backspace"),
        "usage does not mention the keys:\n{stdout}"
    );
}

#[test]
fn version_prints_the_manifest_version() {
    let out = Command::new(bin())
        .arg("--version")
        .output()
        .expect("run opengb");
    assert!(
        out.status.success(),
        "--version exited with {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    // The PLAN ruling's local release proof: the build prints the manifest's
    // version (single-sourced in the root Cargo.toml; cargo hands that same
    // value to the binary as CARGO_PKG_VERSION — never opengb's own output).
    let want = env!("CARGO_PKG_VERSION");
    assert!(
        stdout.contains(want),
        "--version does not print the manifest version {want}: {stdout}"
    );
}

#[test]
fn no_rom_points_at_usage() {
    let out = Command::new(bin()).output().expect("run opengb");
    assert!(!out.status.success(), "a no-args run must not succeed");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.contains("--help"),
        "no-args message does not point at the usage:\n{text}"
    );
}
