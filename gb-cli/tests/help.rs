//! M9: `--help` prints usage and exits 0 (the first probe a person tries);
//! running with no ROM at all points at that usage instead of a bare
//! "no ROM given". Expected flags/keys are the ones GOAL.md documents —
//! never gb-cli's own output.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gb-cli")
}

#[test]
fn help_exits_zero_and_lists_the_documented_flags() {
    let out = Command::new(bin())
        .arg("--help")
        .output()
        .expect("run gb-cli");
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
fn no_rom_points_at_usage() {
    let out = Command::new(bin()).output().expect("run gb-cli");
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
