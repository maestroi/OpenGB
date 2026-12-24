//! CLI terminal-mode tests (M4 + T2 goal change): running without `--headless`
//! where there is no usable terminal — every stdio piped, so crossterm's size
//! query fails — must print ONE line and exit 0; it must never print the old
//! "terminal mode arrives at M4" stub, never panic, and (T2: scale-to-fit
//! replaced the one-line "needs 160x73" refusal) must not claim a 160x73
//! minimum that no longer exists. The scaled path itself is pinned by
//! t2_scale.rs and checks/m4.sh's small-terminal gate.

use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

fn acid2() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb").to_string()
}

/// All stdio piped → no tty; crossterm's size query fails → the one-line path.
#[test]
fn terminal_mode_without_tty_is_one_line_and_exits_zero() {
    let out = Command::new(bin())
        .arg(acid2())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run opengb");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "no-tty run must exit 0, got {:?}: {text}",
        out.status.code()
    );
    assert_eq!(
        text.lines().count(),
        1,
        "expected exactly one line, got: {text}"
    );
    assert!(
        !text.contains("160x73"),
        "T2 scale-to-fit removed the 160x73 minimum, got: {text}"
    );
    assert!(
        text.contains("terminal size unknown"),
        "one line must say the size is unknown, got: {text}"
    );
}
