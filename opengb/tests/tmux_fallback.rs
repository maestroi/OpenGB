//! tmux keeps the half-block picture (regression for the six done-gate).
//!
//! `openloop play` runs the program inside a tmux session, and tmux answers
//! DA1 with a sixel level code (tmux 3.4's own answer, captured from a pane:
//! `ESC[?1;2;4c`), so the program's sixel rung triggers. But the pane's
//! contents — capture-pane, scrollback, logs — are text only: a graphics rung
//! is invisible to every reader of the pane, which blanked the six play-based
//! gates (m4/m8/M8a/T1/T2/M10) at the DONE claim. GOAL.md's authoritative
//! picture is the half-block drawing, so inside tmux (TMUX set — tmux sets it
//! in every process of a pane) the program must keep the half-block path.
//!
//! Red on the pre-fix binary: with tmux's DA1 answer injected it takes the
//! sixel rung — DCS sixel data, no half-block glyphs, blank to capture-pane.
//! Green after: half-block picture + status line, no graphics rung.

use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The binary's own probes, and tmux's documented answer to them.
type SpawnedPty = (Arc<Mutex<ChildStdin>>, Arc<Mutex<Vec<u8>>>, Guard);
const DA1_QUERY: &[u8] = b"\x1b[c";
/// tmux 3.4's DA1 answer, captured from a real tmux pane (level 4 = sixel).
const TMUX_DA1: &[u8] = b"\x1b[?1;2;4c";
/// Half-block glyphs of the picture (U+2580/2584/2588 in UTF-8).
const HALF_BLOCKS: [&[u8]; 3] = [b"\xe2\x96\x80", b"\xe2\x96\x84", b"\xe2\x96\x88"];

fn count(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len()).filter(|w| *w == needle).count()
}

fn any(hay: &[u8], needles: &[&[u8]]) -> bool {
    needles.iter().any(|n| count(hay, n) > 0)
}

/// Esc on the way out (the product's own quit key); kill only what we spawned.
struct Guard(Option<Child>, Option<Arc<Mutex<ChildStdin>>>);

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(stdin) = self.1.as_ref() {
            let mut s = stdin.lock().unwrap();
            let _ = s.write_all(b"\x1b");
            let _ = s.flush();
        }
        if let Some(child) = self.0.as_mut() {
            for _ in 0..20 {
                if child.try_wait().ok().flatten().is_some() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// The real binary on a raw pty (script(1) + stty) with TMUX set, exactly as
/// tmux sets it inside a pane.
fn spawn_tmux_pty() -> SpawnedPty {
    let bin = env!("CARGO_BIN_EXE_opengb");
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/libbet.gb");
    let cmd = format!("stty rows 80 cols 160; exec '{bin}' '{rom}'");
    let mut child = Command::new("script")
        .args(["-qefc", &cmd, "/dev/null"])
        .env("TMUX", "/tmp/tmux-1000/tmux-fallback-test,1234,0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn script(1)");
    let stdin = Arc::new(Mutex::new(child.stdin.take().unwrap()));
    let stdout = child.stdout.take().unwrap();
    let buf = Arc::new(Mutex::new(Vec::new()));
    {
        let buf = Arc::clone(&buf);
        std::thread::spawn(move || {
            let mut stdout = stdout;
            let mut chunk = [0u8; 1 << 16];
            loop {
                match stdout.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .extend_from_slice(&chunk[..n]),
                }
            }
        });
    }
    (
        Arc::clone(&stdin),
        buf,
        Guard(Some(child), Some(Arc::clone(&stdin))),
    )
}

use std::io::{Read, Write};

#[test]
fn tmux_pane_keeps_the_half_block_picture() {
    let (stdin, buf, _guard) = spawn_tmux_pty();
    let t0 = Instant::now();
    let mut answered = 0usize;
    let settled = loop {
        let b = buf.lock().unwrap();
        // A graphics rung here is the bug: invisible to every text reader.
        assert_eq!(
            count(&b, b"\x1bPq"),
            0,
            "the tmux pane took the sixel rung (DCS sixel data): the picture is \
             blank to capture-pane — inside tmux the half-block path must stay"
        );
        assert!(
            count(&b, b"File=") == 0,
            "an iTerm inline image fired inside tmux"
        );
        // The only APC allowed is the detection probe itself (image id 31,
        // action a=q); a kitty frame would carry image id 1.
        let mut apc_ok = true;
        let mut i = 0;
        while let Some(p) = b[i..].windows(3).position(|w| w == b"\x1b_G") {
            if !b[i + p + 3..].starts_with(b"i=31,") {
                apc_ok = false;
                break;
            }
            i += p + 3;
        }
        assert!(apc_ok, "a kitty APC frame fired inside tmux");
        if answered < 2 && count(&b, DA1_QUERY) > answered {
            drop(b);
            stdin.lock().unwrap().write_all(TMUX_DA1).unwrap();
            answered += 1;
            continue;
        }
        if any(&b, &HALF_BLOCKS) && count(&b, b"LIBBET") > 0 {
            break b.len();
        }
        if t0.elapsed() > Duration::from_secs(30) {
            panic!(
                "no half-block picture + status line within 30 s (last {} bytes: {:?})",
                b.len(),
                &b[b.len().saturating_sub(160)..]
            );
        }
        drop(b);
        std::thread::sleep(Duration::from_millis(25));
    };
    assert!(settled > 0);
    // The picture is text all the way down: no alternate-screen graphics left.
    let b = buf.lock().unwrap();
    assert!(any(&b, &HALF_BLOCKS), "no half-block glyph ever drawn");
    assert!(
        count(&b, b"LIBBET") > 0,
        "status line never showed the title"
    );
}
