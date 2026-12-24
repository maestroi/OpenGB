//! Goal 3 M2 (GOAL.md "How a person uses it"): live F5/F9 save states —
//! `--help` and the status line list `F5`, `F9` and `p`; the status line
//! confirms `STATE SAVED` / `STATE LOADED` / `NO STATE`; the state file
//! lives next to the ROM as `<ROM name>.state`.

use std::path::{Path, PathBuf};
use std::process::Command;

use opengb::{statefile, term};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

/// The last line of a `screen_text` frame with SGR and NBSP padding
/// stripped (pause.rs's helper, re-stated here so this file stands alone).
fn status_line(text: &str) -> String {
    let last = text.lines().last().unwrap();
    let mut out = String::new();
    let mut chars = last.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c2 in chars.by_ref() {
                if c2 == 'm' {
                    break;
                }
            }
        } else if c != '\u{a0}' {
            out.push(c);
        }
    }
    out
}

#[test]
fn help_lists_f5_f9_and_p() {
    let out = Command::new(bin())
        .arg("--help")
        .output()
        .expect("run opengb");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    for want in ["F5: save state", "F9: load state", "p: pause"] {
        assert!(
            stdout.contains(want),
            "--help does not list {want}:\n{stdout}"
        );
    }
}

#[test]
fn status_line_lists_f5_f9_and_p() {
    let frame = [0u8; 160 * 144];
    let status = status_line(&term::screen_text(&frame, "LIBBET"));
    for want in ["F5", "F9", "p: pause"] {
        assert!(
            status.contains(want),
            "status line does not list {want}: {status}"
        );
    }
}

#[test]
fn status_shows_the_state_notices() {
    let frame = [0u8; 160 * 144];
    for notice in ["STATE SAVED", "STATE LOADED", "NO STATE"] {
        let text = term::screen_text_with_notice(&frame, "LIBBET", Some(notice));
        let status = status_line(&text);
        assert!(
            status.contains(notice),
            "status line does not show {notice}: {status}"
        );
    }
}

#[test]
fn state_file_lives_beside_the_rom() {
    // GOAL.md: "one state per game, in `<ROM name>.state` next to the ROM".
    let p: PathBuf = statefile::state_path(Path::new("/tmp/opencode/g3/tobu.gb"));
    assert_eq!(p, Path::new("/tmp/opencode/g3/tobu.state"));
}
