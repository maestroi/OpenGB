//! M10: the release-readiness minor bump from 0.1.0. PLAN.md / GOAL.md
//! "Done means" require a new release at a minor version newer than 0.1.0;
//! the local proof is that the built binary prints that version. The
//! expected value is the PLAN's minor bump (0.2.0), not opengb's own output.

use std::process::Command;

#[test]
fn version_is_the_minor_bump_from_0_1_0() {
    let out = Command::new(env!("CARGO_BIN_EXE_opengb"))
        .arg("--version")
        .output()
        .expect("run opengb --version");
    assert!(out.status.success(), "--version exited {:?}", out.status);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.trim(),
        "opengb 0.2.0",
        "--version must print the minor bump from 0.1.0"
    );
}
