//! Clean exit (old done-gate `fix: [ux] clean exit prints no error`): after
//! `q`/`Esc` quits the game normally, the pane returns to the shell with no
//! "terminal size unknown" (or any error) message — a clean quit is silent.
//!
//! Drives the built opengb on a raw pty (script(1) + stty, the t1_term
//! pattern): wait for the status line, press `q`, wait for the child to
//! exit, then judge the whole captured stream. Red on the pre-fix binary:
//! `run_terminal` fell through `term::run()`'s Ok into `too_small(None)`
//! and printed `opengb: terminal size unknown` after a clean quit.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn q_quit_is_silent() {
    let bin = env!("CARGO_BIN_EXE_opengb");
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/libbet.gb");
    let cmd = format!("stty rows 80 cols 160; exec '{bin}' '{rom}'");
    let mut child = Command::new("script")
        .args(["-qefc", &cmd, "/dev/null"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn script(1)");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 1 << 16];

    // Wait for the status line (it carries the cart title).
    let t0 = Instant::now();
    loop {
        assert!(
            t0.elapsed() < Duration::from_secs(30),
            "no status line (LIBBET) within 30s — terminal mode never started"
        );
        match stdout.read(&mut chunk) {
            Ok(0) | Err(_) => panic!("child exited before the status line"),
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.windows(6).any(|w| w == b"LIBBET") {
                    break;
                }
            }
        }
    }

    stdin.write_all(b"q").unwrap();
    stdin.flush().unwrap();
    let status = child.wait().expect("wait for script(1)");
    while let Ok(n) = stdout.read(&mut chunk) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let text = String::from_utf8_lossy(&buf).into_owned();
    assert_eq!(status.code(), Some(0), "clean quit must exit 0: {text}");
    assert!(
        !text.contains("terminal size unknown"),
        "clean quit printed a size error after term::run() returned Ok:\n{text}"
    );
    assert!(
        !text.contains("terminal failed"),
        "clean quit reported a terminal failure:\n{text}"
    );
}
