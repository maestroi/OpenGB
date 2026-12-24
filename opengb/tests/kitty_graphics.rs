//! T3 — the kitty graphics rung (goal change: a real-pixel picture on
//! kitty-family terminals). This harness answers the protocol's documented
//! probe (graphics-protocol.rst "Querying support and available transmission
//! mediums": the query action `a=q` followed by DA1 — a reply to the query
//! means the terminal speaks the protocol, a DA1 answer without one means it
//! does not) on a raw pty, answers CSI 14t with a known pixel window, and
//! then judges the binary's APC G image chunks: the decoded pixels (base64
//! payloads of the f=24 chunks, s x v from the control data) must equal a
//! headless --screenshot of the same step count, nearest-neighbour upscaled
//! by the whole-number scale that pixel window implies — the headless run is
//! the reference, never our own capture. The step count is not the image
//! count: the play loop steps once per elapsed frame interval and draws only
//! the latest frame, so a slow draw drops drawn frames (catch-up, GOAL.md
//! M6) without dropping game time. The test recovers the true step count by
//! scanning `Gb` in-process, bounded by wall-clock elapsed, then proves the
//! same count headless.
//!
//! Red on the pre-T3 binary: it never sends the probe (no `a=q` APC in its
//! output), so the first wait fails — there are no image chunks at all.

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};
use opengb::graphics::SHADES;

const WIN_H: u32 = 576; // the pixel window answered to CSI 14t (h before w)
const WIN_W: u32 = 640;
const SCALE: usize = 4; // the whole-number scale: min(640/160, 576/144)
const IMG_W: usize = 160 * SCALE;
const IMG_H: usize = 144 * SCALE;
type Rgb = (u8, u8, u8);

/// Standard-alphabet base64 decode (the test's own, small).
fn b64_decode(s: &[u8]) -> Vec<u8> {
    fn v(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let mut acc = 0u32;
    let mut n = 0;
    for &c in s {
        if c == b'=' {
            break;
        }
        if let Some(x) = v(c) {
            acc = (acc << 6) | x;
            n += 6;
            if n >= 8 {
                n -= 8;
                out.push((acc >> n) as u8);
            }
        }
    }
    out
}

/// The newest complete APC G image parsed from the raw stream:
/// (declared width, declared height, rgb pixels). Only the first chunk of an
/// image carries s/v/a (the protocol's rule); later chunks carry only m.
#[derive(Default)]
struct ApCatcher {
    image: Option<(usize, usize, Vec<u8>)>, // in progress
    done: Option<(usize, usize, Vec<u8>)>,  // newest complete
    completes: usize,                       // complete images parsed so far
    pos: usize,
}

impl ApCatcher {
    fn feed(&mut self, data: &[u8]) {
        let mut i = self.pos;
        while i + 3 <= data.len() {
            // skip to the next APC graphics opener
            match data[i..].windows(3).position(|w| w == b"\x1b_G") {
                None => {
                    self.pos = (data.len()).saturating_sub(2).max(i);
                    return;
                }
                Some(off) => i += off,
            }
            let Some(st) = data[i + 3..].windows(2).position(|w| w == b"\x1b\\") else {
                break; // sequence cut mid-stream: resume at the opener
            };
            let body = &data[i + 3..i + 3 + st];
            // control data before the first `;`, payload after — a delete
            // (`a=d`) carries neither `;` nor payload
            let (ctrl, payload) = match body.iter().position(|&b| b == b';') {
                Some(semi) => (&body[..semi], &body[semi + 1..]),
                None => (body, &[][..]),
            };
            let mut w = None;
            let mut h = None;
            let mut transmit = false;
            let mut last = false;
            for kv in ctrl.split(|&b| b == b',') {
                if kv.len() < 3 {
                    continue;
                }
                let (k, v) = (kv[0], &kv[2..]); // "k=v"
                let num = || {
                    std::str::from_utf8(v)
                        .ok()
                        .and_then(|s| s.parse::<usize>().ok())
                };
                match k {
                    b'a' => transmit = v == b"T",
                    b's' => w = num(),
                    b'v' => h = num(),
                    b'm' => last = v == b"0",
                    _ => {}
                }
            }
            if let (Some(w), Some(h)) = (w, h) {
                if transmit || self.image.is_none() {
                    self.image = Some((w, h, Vec::new()));
                }
            }
            if let Some(cur) = self.image.as_mut() {
                cur.2.extend_from_slice(&b64_decode(payload));
            }
            if last {
                self.done = self.image.take();
                self.completes += 1;
            }
            self.pos = i + 3 + st + 2;
            i = self.pos;
        }
        self.pos = self.pos.max(i);
    }
}

fn count(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len()).filter(|w| *w == needle).count()
}

fn write_png(path: &std::path::Path, rgb: &[u8], w: u32, h: u32) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(rgb).unwrap();
}

/// Read the headless screenshot (grayscale PNG) as RGB with the png decoder
/// (an independent reader), then upscale by nearest neighbour — every source
/// pixel becomes a SCALE x SCALE block, the documented whole-number scale.
fn ref_upscaled(path: &std::path::Path) -> Vec<u8> {
    let file = std::fs::File::open(path).unwrap();
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (160, 144));
    let gray: Vec<Rgb> = match info.color_type {
        png::ColorType::Grayscale => buf.iter().map(|&g| (g, g, g)).collect(),
        png::ColorType::Rgb => buf.chunks(3).map(|c| (c[0], c[1], c[2])).collect(),
        other => panic!("unexpected screenshot color type {other:?}"),
    };
    let mut out = Vec::with_capacity(IMG_W * IMG_H * 3);
    // Nearest neighbour: each source row is emitted SCALE times (vertical),
    // and within each emitted row every pixel is repeated SCALE times
    // (horizontal) — the row loop must sit outside the column loop.
    for y in 0..144 {
        for _ in 0..SCALE {
            for x in 0..160 {
                let c = gray[y * 160 + x];
                for _ in 0..SCALE {
                    out.extend_from_slice(&[c.0, c.1, c.2]);
                }
            }
        }
    }
    out
}

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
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

/// Whether the kitty image `px` (160×144 upscaled by `scale`, RGB) is
/// exactly `frame` through SHADES. A strided sample rejects most candidates
/// cheaply; survivors get the full block-by-block check.
fn image_matches(frame: &[u8], px: &[u8], scale: usize) -> bool {
    let block = |y: usize, x: usize| -> bool {
        let c = SHADES[(frame[y * 160 + x] & 3) as usize];
        for dy in 0..scale {
            for dx in 0..scale {
                let o = ((y * scale + dy) * 160 * scale + x * scale + dx) * 3;
                if px[o..o + 3] != [c.0, c.1, c.2] {
                    return false;
                }
            }
        }
        true
    };
    for y in (0..144).step_by(5) {
        for x in (0..160).step_by(5) {
            if !block(y, x) {
                return false;
            }
        }
    }
    (0..144).all(|y| (0..160).all(|x| block(y, x)))
}

#[test]
fn kitty_probe_gets_real_pixel_frames_matching_headless() {
    let bin = env!("CARGO_BIN_EXE_opengb");
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/libbet.gb");
    let root = repo_root();
    let git_dir = String::from_utf8_lossy(
        &Command::new("git")
            .args(["rev-parse", "--git-dir"])
            .current_dir(&root)
            .output()
            .unwrap()
            .stdout,
    )
    .trim()
    .to_string();
    let evid = if std::path::Path::new(&git_dir).is_absolute() {
        std::path::PathBuf::from(git_dir)
    } else {
        root.join(&git_dir)
    }
    .join("openloop-evidence");
    std::fs::create_dir_all(&evid).unwrap();

    // The play loop's deadlines are wall-clock anchored, so the step count
    // behind the last image is bounded by the elapsed time since spawn.
    let t_start = Instant::now();
    // A raw pty (script(1) + stty); the cell size is irrelevant to the
    // graphics path, which scales from the pixel window.
    let cmd = format!("stty rows 80 cols 160; exec '{bin}' '{rom}'");
    let mut child = Command::new("script")
        .args(["-qefc", &cmd, "/dev/null"])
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
                    Ok(n) => buf.lock().unwrap().extend_from_slice(&chunk[..n]),
                }
            }
        });
    }
    let _guard = Guard(Some(child), Some(Arc::clone(&stdin)));
    let catcher = Arc::new(Mutex::new(ApCatcher::default()));

    let wait = |pred: &dyn Fn(&[u8]) -> bool, timeout: Duration| {
        let t0 = Instant::now();
        while t0.elapsed() < timeout {
            if pred(&buf.lock().unwrap()) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        pred(&buf.lock().unwrap())
    };
    let send = |bytes: &[u8]| stdin.lock().unwrap().write_all(bytes).unwrap();

    // 1. The documented probe: the APC query action (a=q), then DA1, in that
    //    order. The pre-T3 binary sends neither — this is the red.
    assert!(
        wait(&|b: &[u8]| count(b, b"a=q,") > 0, Duration::from_secs(15)),
        "the binary never sent the documented probe (APC query action a=q) — no kitty detection"
    );
    let at = {
        let b = buf.lock().unwrap();
        (
            b.windows(4).position(|w| w == b"a=q,"),
            b.windows(3).position(|w| w == b"\x1b[c"),
        )
    };
    assert!(
        at.0.is_some() && at.1.is_some() && at.0 < at.1,
        "the query action was not followed by DA1: {at:?}"
    );
    // Answer the probe: OK to the query (the protocol's reply), then DA1.
    send(b"\x1b_Gi=31;OK\x1b\\\x1b[?62;22c");

    // 2. The pixel window: CSI 14t answered ESC[4;<h>;<w>t (h before w, per
    //    the spec). The scale the harness expects is derived from this.
    assert!(
        wait(
            &|b: &[u8]| count(b, b"\x1b[14t") > 0,
            Duration::from_secs(10)
        ),
        "no CSI 14t window-pixel query after the probe was answered"
    );
    send(format!("\x1b[4;{WIN_H};{WIN_W}t").as_bytes());

    // 3. Real-pixel frames: wait for plenty of complete images — the libbet
    //    copyright screen is blank until ~frame 120 (png.py on the headless
    //    output says blank at 20 and 60, notblank at 120) — then parse and
    //    judge the newest complete one against the headless reference of the
    //    same frame count.
    assert!(
        wait(
            &{
                let catcher = Arc::clone(&catcher);
                move |b: &[u8]| {
                    let mut c = catcher.lock().unwrap();
                    c.feed(b); // incremental: resumes at its own pos
                    c.completes >= 150
                }
            },
            Duration::from_secs(120)
        ),
        "the probe was answered but fewer than 150 complete APC G images arrived"
    );
    let t_obs = Instant::now();
    let catcher = match std::sync::Arc::try_unwrap(catcher) {
        Ok(m) => m.into_inner().unwrap_or_else(|e| e.into_inner()),
        Err(_) => panic!("the waiter still holds its Arc"),
    };
    let frames = catcher.completes;
    let (w, h, img) = catcher
        .done
        .expect("m=0 chunks seen but no complete APC G image parsed");
    assert!(
        !img.chunks(3).all(|c| c == &img[0..3]),
        "the judged frame is blank — the compare would prove nothing"
    );
    assert_eq!(
        (w, h),
        (IMG_W, IMG_H),
        "image is {w}x{h}, expected the whole-number scale {SCALE} x 160x144"
    );
    assert_eq!(img.len(), IMG_W * IMG_H * 3, "decoded pixel count");

    // The judged image is a real game frame at some step count: at least one
    // step per image drawn, and no more steps than frame intervals elapsed
    // since spawn. Scan Gb in-process for the exact match (the pre-catch-up
    // assumption `frames == images` fails whenever a slow draw steps more
    // than once, e.g. under load: diff 32448 px at row 8 col 160).
    let frame_dur = CYCLES_PER_FRAME as f64 / 4_194_304.0;
    let upper = (1.0 + t_obs.duration_since(t_start).as_secs_f64() / frame_dur) as u32;
    let upper = upper.max(frames as u32);
    let cart = Cartridge::load(&std::fs::read(rom).unwrap()).unwrap();
    let mut gb = Gb::new(&cart);
    let mut matched: Option<u32> = None;
    for s in 1..=upper {
        gb.step(CYCLES_PER_FRAME);
        if (s as usize) < frames {
            continue; // each image took at least one step
        }
        if image_matches(gb.frame_buffer(), &img, SCALE) {
            matched = Some(s);
            break;
        }
    }
    let frames = matched.unwrap_or_else(|| {
        panic!(
            "no step count in {frames}..={upper} reproduces the judged kitty picture \
             ({frames} images) — the drawn frame is not a real game frame"
        )
    });

    // The headless reference of the same step count — never our own capture.
    let ref_path = evid.join("kitty_graphics.ref.png");
    let full_path = std::env::temp_dir().join("kitty_graphics.full.png");
    let st = Command::new(bin)
        .args([
            "--headless",
            "--frames",
            &frames.to_string(),
            "--screenshot",
        ])
        .arg(&full_path)
        .arg(rom)
        .status()
        .expect("run the headless reference");
    assert!(st.success(), "the headless reference run failed");
    let expect = ref_upscaled(&full_path);
    write_png(&ref_path, &expect, IMG_W as u32, IMG_H as u32);

    // Exact compare, first divergent pixel for the report.
    let mut first: Option<(usize, usize, Rgb, Rgb)> = None;
    let mut n_diff = 0usize;
    for p in 0..(IMG_W * IMG_H) {
        let (o, r) = (&img[p * 3..p * 3 + 3], &expect[p * 3..p * 3 + 3]);
        if o != r {
            n_diff += 1;
            if first.is_none() {
                first = Some((p / IMG_W, p % IMG_W, (o[0], o[1], o[2]), (r[0], r[1], r[2])));
            }
        }
    }
    write_png(
        &evid.join("kitty_graphics.png"),
        &img,
        IMG_W as u32,
        IMG_H as u32,
    );
    let report = format!(
        "frames={frames}\n{IMG_W}x{IMG_H} image vs headless {SCALE}x-upscaled screenshot: diff {n_diff} px\nfirst divergent pixel: {}",
        match first {
            Some((y, x, o, r)) => format!("row {y} col {x}: terminal #{:02X}{:02X}{:02X} vs headless #{:02X}{:02X}{:02X}", o.0, o.1, o.2, r.0, r.1, r.2),
            None => "none".to_string(),
        }
    );
    std::fs::write(evid.join("kitty_graphics.txt"), format!("{report}\n")).unwrap();
    assert_eq!(
        n_diff, 0,
        "the kitty picture departs from the scaled headless picture:\n{report}"
    );
}
