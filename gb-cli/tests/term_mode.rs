//! CLI terminal-mode tests (M4): running without `--headless` where there is
//! no usable terminal must print ONE line naming the size the terminal needs
//! (160x73) and exit 0 (checks/m4.sh drives exactly that case through
//! `openloop play ... ended`); it must never print the old "terminal mode
//! arrives at M4" stub and never panic.

use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_gb-cli")
}

fn acid2() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/dmg-acid2.gb").to_string()
}

/// All stdio piped → no tty; crossterm's size query fails → the too-small path.
#[test]
fn terminal_mode_without_tty_names_the_size_it_needs() {
    let out = Command::new(bin())
        .arg(acid2())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run gb-cli");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "too-small terminal must exit 0, got {:?}: {text}",
        out.status.code()
    );
    assert!(
        text.contains("160x73"),
        "one line must name the needed size 160x73, got: {text}"
    );
    assert_eq!(
        text.lines().count(),
        1,
        "expected exactly one line, got: {text}"
    );
}
