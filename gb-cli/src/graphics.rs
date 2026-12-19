//! graphics.rs — the real-pixel rungs (T3 goal change). Detection is a
//! cascade of each protocol's own documented probe, on one tty:
//! 1. kitty graphics (graphics-protocol.rst, "Querying support and available
//!    transmission mediums"): the query action `a=q` followed by DA1 — a reply
//!    to the query means the terminal speaks the protocol. When detected, the
//!    160×144 framebuffer goes out as real pixels: RGB (`f=24`) at a
//!    whole-number scale from the window's pixel size (CSI 14t), sent as APC G
//!    chunks (`q=1` to silence the per-frame acknowledgements; the image ids
//!    alternate so each frame's delete removes the buried image, never the
//!    displayed one — T6).
//! 2. sixel, when the APC probe is unanswered: the documented sixel query is
//!    DA1 — DEC graphics terminals answer Primary DA with level code 4,
//!    "Sixel graphics" (xterm's control-sequence reference, "Send Device
//!    Attributes (Primary DA), DEC graphics terminals"). Frames go out as DCS
//!    sixel images (`sixel_frame`).
//! 3. iTerm2 inline images, when neither is answered: iTerm2's Feature
//!    Reporting (feature-reporting spec) — query `OSC 1337;Capabilities`,
//!    reply `Capabilities=<codes>`; FILE (the OSC 1337 `File=` inline-image
//!    protocol) is code `F`. Frames go out as base64 PNGs (`iterm_frame`).
//!
//! Terminals that answer none keep term.rs's half-block path untouched, and
//! neither does tmux (a multiplexer whose pane contents are text-only): with
//! TMUX set, detect() returns None without probing.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::time::{Duration, Instant};

/// GOAL.md grey shades for colors 0–3 (lightest to darkest), as RGB.
pub const SHADES: [(u8, u8, u8); 4] = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)];

/// Which real-pixel backend the terminal speaks (T3's cascade), with the
/// kitty pixel window when it is kitty.
pub enum Backend {
    Kitty(u32, u32),
    Sixel,
    ITerm,
}

/// The probe's image id (the protocol's own example uses 31).
const PROBE_ID: u32 = 31;
/// The frame image's ids: every frame retransmits, but the ids ALTERNATE
/// (T6): a frame deletes the id it is about to send — the image buried under
/// the displayed one — so the displayed picture is never removed before its
/// replacement is complete. Deleting the displayed id instead blacks the
/// screen for the whole upload (61 ms at s=8, longer than the 17 ms frame),
/// which is why the picture never appeared in a real kitty window.
pub const IMG_IDS: [u32; 2] = [1, 2];
/// Raw bytes per chunk: 3072 bytes base64-encode to exactly 4096 characters,
/// a multiple of 4 — the protocol's chunk-size rules.
const CHUNK: usize = 3072;
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The window size in pixels (width, height) if the terminal answers the
/// documented probe and CSI 14t with a nonzero size; None when it does not
/// speak any of the three protocols — the half-block path stays.
pub fn detect() -> Option<Backend> {
    // tmux is a multiplexer, not a terminal: its pane answers DA1 with a
    // sixel level code (tmux 3.4's own answer: ESC[?1;2;4c) and tmux can
    // render sixel, but the pane's contents — capture-pane, scrollback,
    // logs — are text only, so a graphics rung here is invisible to every
    // reader of the pane. GOAL.md's picture is the half-block drawing, so
    // inside tmux (TMUX set — tmux sets it in every process of a pane) the
    // half-block path stays; the rungs remain for terminals that speak them
    // directly.
    if std::env::var_os("TMUX").is_some() {
        return None;
    }
    let mut tty = open_tty()?;
    // The documented kitty probe: query action a=q, then DA1.
    let _ = tty.write_all(b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c");
    let _ = tty.flush();
    // A reply to our query (OK or an error) means support; a DA1 answer
    // without one does not. Terminals that never answer cost one timeout at
    // startup; support is answered immediately (the protocol requires it).
    if read_until(&mut tty, query_answered, Duration::from_millis(500)).is_some() {
        let (h, w) = query_csi(&mut tty, 14, 4)?; // reply: ESC[4;<h>;<w>t
        return (w > 0 && h > 0).then_some(Backend::Kitty(w, h));
    }
    // Sixel query: DA1 again. DEC graphics terminals answer Primary DA with
    // level code 4 = Sixel graphics; a DA without it (or no answer) is not.
    let _ = tty.write_all(b"\x1b[c");
    let _ = tty.flush();
    if read_until(&mut tty, da_sixel, Duration::from_millis(300)).is_some() {
        return Some(Backend::Sixel);
    }
    // iTerm2 Feature Reporting: the spec's query and reply (Capabilities =
    // <codes>); FILE — the OSC 1337 File= inline-image protocol — is F.
    let _ = tty.write_all(b"\x1b]1337;Capabilities\x07");
    let _ = tty.flush();
    if read_until(&mut tty, caps_file, Duration::from_millis(300)).is_some() {
        return Some(Backend::ITerm);
    }
    None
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

/// True when a DA answer (`CSI ... c`) carries level code 4 — Sixel graphics
/// (xterm's reference: "Ps = 4 → Sixel graphics" for DEC graphics terminals).
fn da_sixel(buf: &[u8]) -> bool {
    let mut i = 0;
    while let Some(p) = buf[i..].windows(2).position(|w| w == b"\x1b[") {
        let mut j = i + p + 2;
        while j < buf.len() && (0x30..=0x3f).contains(&buf[j]) {
            j += 1; // parameter bytes (digits, ';', '?')
        }
        while j < buf.len() && (0x20..=0x2f).contains(&buf[j]) {
            j += 1; // intermediate bytes
        }
        if j < buf.len() && buf[j] == b'c' {
            let params = &buf[i + p + 2..j];
            if params.split(|&b| b == b';').any(|p| p == &b"4"[..]) {
                return true;
            }
        }
        i = j + 1;
    }
    false
}

/// True when a Feature Reporting reply (`OSC 1337;Capabilities=<codes>`) is
/// in buf and advertises FILE (inline images), code `F` per the spec's code
/// table. Only the alnum prefix of the FeatureString counts (the spec's rule);
/// tokens are `[A-Z][a-z]*[0-9]*`.
fn caps_file(buf: &[u8]) -> bool {
    const Q: &[u8] = b"\x1b]1337;Capabilities";
    let mut i = 0;
    while let Some(p) = buf[i..].windows(Q.len()).position(|w| w == Q) {
        let mut j = i + p + Q.len();
        while j < buf.len() && buf[j] == b' ' {
            j += 1; // spaces are ignorable
        }
        if buf.get(j) == Some(&b'=') {
            let k = j + 1;
            let mut m = 0;
            while k + m < buf.len() && buf[k + m].is_ascii_alphanumeric() {
                m += 1;
            }
            let codes = &buf[k..k + m];
            let mut t = 0;
            while t < codes.len() {
                let s = t;
                t += 1;
                while t < codes.len() && codes[t].is_ascii_lowercase() {
                    t += 1;
                }
                while t < codes.len() && codes[t].is_ascii_digit() {
                    t += 1;
                }
                if codes[s..t] == b"F"[..] {
                    return true;
                }
            }
        }
        i = j + 1;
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

/// The delete that precedes every frame's put: the id the frame is about to
/// transmit (the image buried under the displayed one — T6), `d=i` the
/// protocol's delete-by-image-id key. Sent before each frame so the previous
/// image is replaced exactly once without ever blanking the screen: a put
/// without its delete accumulates images (the strobe, T4), a delete of the
/// displayed id blanks the screen until the upload completes (T6).
pub fn apc_delete(id: u32) -> Vec<u8> {
    format!("\x1b_Ga=d,d=i,i={id}\x1b\\").into_bytes()
}

/// One frame as APC G chunks: RGB (f=24) at whole-number scale, image id
/// `id` (the frame's turn in the alternating pair), q=1 (no per-frame
/// acknowledgements to read back), chunked per the protocol — only the first
/// chunk carries the control data, later chunks carry only m.
pub fn apc_frame(frame: &[u8], scale: usize, id: u32) -> Vec<u8> {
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
            format!("a=T,f=24,s={w},v={h},i={id},q=1,m={m}")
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

/// The four GOAL shades as Sixel RGB-intensity percentages (the documented
/// form: a register is `#n;2;r;g;b` with each channel a 0–100 intensity;
/// rgb = pct * 255 / 100, within Sixel's 1% quantization of 255/170/85/0).
const SIXEL_PCT: [(u8, u8, u8); 4] = [(100, 100, 100), (67, 67, 67), (33, 33, 33), (0, 0, 0)];

/// One frame as a DCS sixel image: 24 bands of 6 rows × 160 columns, four
/// color registers (one per GOAL shade). Sixel convention (libsixel's
/// encoder): bit i of a sixel character is row i of its band, i = 0 the top
/// row. `$` overprints the next register on the same band, `-` moves to the
/// next band; runs of >= 2 identical characters become `!<n><char>` (RLE).
pub fn sixel_frame(frame: &[u8]) -> Vec<u8> {
    assert!(frame.len() == 160 * 144, "framebuffer must be 160x144");
    let mut out = Vec::with_capacity(160 * 144 + 512);
    out.extend_from_slice(b"\x1bPq");
    for (k, p) in SIXEL_PCT.iter().enumerate() {
        let _ = write!(out, "#{k};2;{};{};{}", p.0, p.1, p.2);
    }
    let mut vals = [0u8; 160];
    for band in 0..24 {
        for k in 0..4 {
            for (x, v) in vals.iter_mut().enumerate() {
                let mut acc = 0u8;
                for r in 0..6 {
                    if (frame[(band * 6 + r) * 160 + x] & 3) as usize == k {
                        acc |= 1 << r;
                    }
                }
                *v = acc;
            }
            let _ = write!(out, "#{k}");
            let mut x = 0;
            while x < 160 {
                let run = vals[x..].iter().take_while(|&&v| v == vals[x]).count();
                if run >= 2 {
                    let _ = write!(out, "!{run}{}", (63 + vals[x]) as char);
                } else {
                    out.push(63 + vals[x]);
                }
                x += run;
            }
            if k < 3 {
                out.push(b'$');
            }
        }
        if band < 23 {
            out.push(b'-');
        }
    }
    out.extend_from_slice(b"\x1b\\");
    out
}

/// One frame as an iTerm2 inline image: the framebuffer as a 160×144 RGB PNG
/// behind OSC 1337;File= (the Inline Images Protocol: key=value args, colon,
/// base64 payload, BEL; the 1 MiB sequence limit is far away).
pub fn iterm_frame(frame: &[u8]) -> Vec<u8> {
    assert!(frame.len() == 160 * 144, "framebuffer must be 160x144");
    let mut rgb = Vec::with_capacity(160 * 144 * 3);
    for &s in frame {
        let c = SHADES[(s & 3) as usize];
        rgb.extend_from_slice(&[c.0, c.1, c.2]);
    }
    let mut png_bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png_bytes, 160, 144);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().expect("PNG header into a Vec");
        w.write_image_data(&rgb).expect("PNG data into a Vec");
        w.finish().expect("PNG finish into a Vec");
    }
    let mut out = Vec::with_capacity(png_bytes.len() * 2 + 64);
    // name = base64("gb.png"); inline=1 displays it in the session.
    let _ = write!(
        out,
        "\x1b]1337;File=inline=1;size={};name=Z2IucG5n:",
        png_bytes.len()
    );
    b64(&png_bytes, &mut out);
    out.push(7); // BEL terminator (the doc's example; ST ESC \ also works)
    out
}
