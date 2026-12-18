//! graphics.rs — the kitty graphics protocol rung (T3 goal change: a
//! real-pixel picture on kitty-family terminals). Detection is the protocol's
//! own documented probe (graphics-protocol.rst, "Querying support and
//! available transmission mediums"): the query action `a=q` followed by DA1 —
//! a reply to the query means the terminal speaks the protocol, a DA1 answer
//! without one means it does not. When detected, the 160×144 framebuffer goes
//! out as real pixels: RGB (`f=24`) at a whole-number scale from the window's
//! pixel size (CSI 14t), sent as APC G chunks (image id 1, `q=1` to silence
//! the per-frame acknowledgements). Terminals that do not answer the probe
//! keep term.rs's half-block path untouched.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::time::{Duration, Instant};

/// GOAL.md grey shades for colors 0–3 (lightest to darkest), as RGB.
pub const SHADES: [(u8, u8, u8); 4] = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)];

/// The probe's image id (the protocol's own example uses 31).
const PROBE_ID: u32 = 31;
/// The frame image's id: every frame retransmits it (a=T replaces the image),
/// so no placement bookkeeping is needed.
const IMG_ID: u32 = 1;
/// Raw bytes per chunk: 3072 bytes base64-encode to exactly 4096 characters,
/// a multiple of 4 — the protocol's chunk-size rules.
const CHUNK: usize = 3072;
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The window size in pixels (width, height) if the terminal answers the
/// documented probe and CSI 14t with a nonzero size; None when it does not
/// speak the protocol — the half-block path stays.
pub fn detect() -> Option<(u32, u32)> {
    let mut tty = open_tty()?;
    // The documented probe: query action a=q, then DA1.
    let _ = tty.write_all(b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c");
    let _ = tty.flush();
    // A reply to our query (OK or an error) means support; a DA1 answer
    // without one does not. Terminals that never answer cost one timeout at
    // startup; support is answered immediately (the protocol requires it).
    let _ = read_until(&mut tty, query_answered, Duration::from_millis(500))?;
    let (h, w) = query_csi(&mut tty, 14, 4)?; // reply: ESC[4;<h>;<w>t
    (w > 0 && h > 0).then_some((w, h))
}

/// The terminal's cell height in pixels (CSI 16t, reply `ESC[6;<h>;<w>t`),
/// when answered nonzero — the status line's room check.
pub fn cell_height() -> Option<u32> {
    let mut tty = open_tty()?;
    query_csi(&mut tty, 16, 6)
        .map(|(h, _)| h)
        .filter(|h| *h > 0)
}

fn open_tty() -> Option<File> {
    // O_NONBLOCK (0o4000 on Linux and the BSDs/macOS) from open, so the
    // probe reads poll instead of blocking forever on a terminal that
    // never answers.
    let tty = File::options()
        .read(true)
        .write(true)
        .custom_flags(0o4000)
        .open("/dev/tty")
        .ok()?;
    Some(tty)
}

/// Read from the tty until done(&buf) or the timeout (the tty is already in
/// non-blocking mode, so no thread is left blocked on it).
fn read_until(
    tty: &mut File,
    mut done: impl FnMut(&[u8]) -> bool,
    timeout: Duration,
) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    let deadline = Instant::now() + timeout;
    let mut chunk = [0u8; 4096];
    loop {
        if done(&buf) {
            return Some(buf);
        }
        if Instant::now() >= deadline {
            return None;
        }
        match tty.read(&mut chunk) {
            Ok(0) => return None, // the tty closed under us
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(_) => return None,
        }
    }
}

/// True when an APC reply to the probe (carrying PROBE_ID's `i`) is in buf.
fn query_answered(buf: &[u8]) -> bool {
    let id = format!("i={PROBE_ID}");
    let mut i = 0;
    while let Some(p) = buf[i..].windows(3).position(|w| w == b"\x1b_G") {
        let ctrl = i + p + 3;
        if let Some(semi) = buf[ctrl..].iter().position(|&b| b == b';') {
            let ctrl = &buf[ctrl..ctrl + semi];
            if ctrl.split(|&b| b == b',').any(|kv| kv == id.as_bytes()) {
                return true;
            }
        }
        i = ctrl + 1;
    }
    false
}

/// `ESC[<req>t`, then read the reply `ESC[<resp>;<a>;<b>t` (the request and
/// the reply carry different parameters — 14t replies with 4, 16t with 6)
/// and parse it.
fn query_csi(tty: &mut File, req: u8, resp: u8) -> Option<(u32, u32)> {
    let _ = tty.write_all(format!("\x1b[{req}t").as_bytes());
    let _ = tty.flush();
    let buf = read_until(
        tty,
        |b| csi_t(b, resp).is_some(),
        Duration::from_millis(300),
    )?;
    csi_t(&buf, resp)
}

/// The first `ESC[<resp>;<a>;<b>t` in buf, as (a, b).
fn csi_t(buf: &[u8], resp: u8) -> Option<(u32, u32)> {
    let prefix = [0x1b, b'[', b'0' + resp, b';'];
    let p = buf.windows(4).position(|w| *w == prefix)?;
    let rest = &buf[p + 4..];
    let end = rest.iter().position(|&b| b == b't')?;
    let semi = rest[..end].iter().position(|&c| c == b';')?;
    let num = |s: &[u8]| std::str::from_utf8(s).ok().and_then(|s| s.parse().ok());
    Some((num(&rest[..end][..semi])?, num(&rest[..end][semi + 1..])?))
}

/// One frame as APC G chunks: RGB (f=24) at whole-number scale, image id 1,
/// q=1 (no per-frame acknowledgements to read back), chunked per the
/// protocol — only the first chunk carries the control data, later chunks
/// carry only m.
pub fn apc_frame(frame: &[u8], scale: usize) -> Vec<u8> {
    assert!(frame.len() == 160 * 144, "framebuffer must be 160x144");
    let w = 160 * scale;
    let h = 144 * scale;
    // Nearest neighbour: every source pixel becomes a scale x scale block —
    // each source row is emitted `scale` times (vertical), and within each
    // emitted row every pixel is repeated `scale` times (horizontal).
    let mut px = Vec::with_capacity(w * h * 3);
    for row in frame.chunks(160) {
        for _ in 0..scale {
            for &s in row {
                let c = SHADES[(s & 3) as usize];
                for _ in 0..scale {
                    px.extend_from_slice(&[c.0, c.1, c.2]);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(px.len() * 4 / 3 + 256);
    for (n, chunk) in px.chunks(CHUNK).enumerate() {
        let last = (n + 1) * CHUNK >= px.len();
        let m = if last { '0' } else { '1' };
        let ctrl = if n == 0 {
            format!("a=T,f=24,s={w},v={h},i={IMG_ID},q=1,m={m}")
        } else {
            format!("m={m}")
        };
        out.extend_from_slice(b"\x1b_G");
        out.extend_from_slice(ctrl.as_bytes());
        out.push(b';');
        b64(chunk, &mut out);
        out.extend_from_slice(b"\x1b\\");
    }
    out
}

/// Standard-alphabet base64 of `s` appended to `out`.
fn b64(s: &[u8], out: &mut Vec<u8>) {
    for t in s.chunks(3) {
        let n = (t[0] as u32) << 16
            | (t.get(1).copied().unwrap_or(0) as u32) << 8
            | t.get(2).copied().unwrap_or(0) as u32;
        out.push(B64[(n >> 18) as usize & 63]);
        out.push(B64[(n >> 12) as usize & 63]);
        out.push(if t.len() > 1 {
            B64[(n >> 6) as usize & 63]
        } else {
            b'='
        });
        out.push(if t.len() > 2 {
            B64[n as usize & 63]
        } else {
            b'='
        });
    }
}
