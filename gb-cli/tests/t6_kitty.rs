//! T6 — the real-kitty picture reproduction (urgent): in a real kitty window
//! Libbet draws only its status line, the picture stays black (lead trace
//! 2026-12-19 06:54: 1683330/1685616 px shade 0). Diagnosed in a real kitty
//! window (0.32.2, this session): kitty answers the probe and ACCEPTS the
//! chunked frames (OK), and the picture shows only in the instant between a
//! frame's upload completing and the next frame's delete — because every
//! frame deletes the very image id it is about to retransmit, so the
//! displayed picture is removed before its replacement is complete (61 ms of
//! upload at s=8, longer than the 17 ms frame — the screen is black almost
//! always). The fix that makes it visible and stable: alternate the image
//! ids, so each frame's delete removes the image BURIED under the displayed
//! one. This test drives the real binary on a pty answering with real
//! kitty's exact bytes (checks/t6_kitty_pty.py) and judges the stream:
//! detection settles once (one probe), every image preceded by exactly one
//! delete (t4's cadence), the deleted id is never the previous image's id
//! (the no-blank invariant — RED on the current tree: every id is 1), the
//! picture area non-blank, and it equals a headless --screenshot of the
//! same frame count upscaled by the window's whole-number scale (exact).

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const CELLW: usize = 8; // real kitty's cell (CSI 16t: 6;17;8t)
const CELLH: usize = 17;
const C1: usize = 165; // the ticket's window
const R1: usize = 75;
const PW1: usize = 1320; // real kitty's pixel window (CSI 14t: 4;1275;1320t)
const PH1: usize = 1275;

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

fn blank(px: &[u8]) -> bool {
    px.chunks(3).all(|c| c == &px[0..3])
}

/// The stream judge: probe count, (is_image, id) events, the newest complete
/// image's pixels. Deletes carry their target id; a=T chunks carry the image
/// id on their first chunk.
struct Pump {
    probes: usize,
    events: Vec<(bool, u32)>,
    images: usize,
    last_img: Option<(u32, Vec<u8>)>,
    tail: Vec<u8>,
    cut: Option<usize>,
    acc: Option<(u32, Vec<u8>)>, // in-flight image: id + pixels
}

impl Pump {
    fn new() -> Pump {
        Pump {
            probes: 0,
            events: Vec::new(),
            images: 0,
            last_img: None,
            tail: Vec::new(),
            cut: None,
            acc: None,
        }
    }

    fn feed(&mut self, data: &[u8]) {
        self.cut = None;
        let mut i = 0;
        while i < data.len() {
            let esc = match data[i..].iter().position(|&b| b == 0x1b) {
                None => break,
                Some(off) => i + off,
            };
            i = esc;
            if i + 2 >= data.len() {
                self.cut = Some(i);
                break;
            }
            match data[i + 1] {
                b'_' => match data[i + 3..].windows(2).position(|w| w == b"\x1b\\") {
                    None => {
                        self.cut = Some(i);
                        break;
                    }
                    Some(so) => {
                        self.end_apc(&data[i + 3..i + 3 + so]);
                        i += 3 + so + 2;
                    }
                },
                b'[' => {
                    match data[i + 2..]
                        .iter()
                        .position(|&b| (0x40..=0x7e).contains(&b))
                    {
                        None => {
                            self.cut = Some(i);
                            break;
                        }
                        Some(fo) => {
                            i += 2 + fo + 1;
                        }
                    }
                }
                _ => i += 2,
            }
        }
        self.tail.extend_from_slice(data);
        if self.tail.len() > 4096 {
            self.tail.drain(..self.tail.len() - 4096);
        }
    }

    fn end_apc(&mut self, raw: &[u8]) {
        let (ctrl, payload) = match raw.iter().position(|&b| b == b';') {
            Some(p) => (&raw[..p], &raw[p + 1..]),
            None => (raw, &[][..]),
        };
        let mut action = 0u8;
        let mut id = 0u32;
        let mut m0 = false;
        for kv in ctrl.split(|&b| b == b',') {
            if kv.len() < 3 {
                continue;
            }
            let (k, val) = (kv[0], &kv[2..]);
            match k {
                b'a' => action = val[0],
                b'm' => m0 = val == b"0",
                b'i' => {
                    id = std::str::from_utf8(val)
                        .ok()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0)
                }
                _ => {}
            }
        }
        if action == b'q' {
            self.probes += 1; // the detection probe: counted, not an image
            return;
        }
        if action == b'd' {
            self.events.push((false, id)); // delete of image id
            return;
        }
        if action == b'T' {
            self.acc = Some((id, b64_decode(payload)));
            if m0 {
                // a single-chunk image completes here
                let (id, px) = self.acc.take().unwrap();
                self.images += 1;
                self.events.push((true, id));
                self.last_img = Some((id, px));
            }
            return;
        }
        // a continuation chunk: only m (and the in-flight image's pixels)
        if let Some((_, px)) = self.acc.as_mut() {
            px.extend_from_slice(&b64_decode(payload));
            if m0 {
                let (id, px) = self.acc.take().unwrap();
                self.images += 1;
                self.events.push((true, id));
                self.last_img = Some((id, px));
            }
        }
    }
}

/// Every image must be preceded by exactly one delete (t4's cadence rule).
fn cadence(events: &[(bool, u32)]) -> Result<(), String> {
    let mut dels = 0;
    for (n, &(ev, _)) in events.iter().enumerate() {
        if ev {
            if dels != 1 {
                return Err(format!(
                    "image #{} arrived with {dels} deletes before it",
                    n + 1
                ));
            }
            dels = 0;
        } else {
            dels += 1;
        }
    }
    Ok(())
}

/// The no-blank invariant (T6): the image deleted immediately before an
/// image must not be the image displayed before it — a delete of the
/// displayed id blacks the screen for the whole upload (real kitty: 61 ms at
/// s=8 > the 17 ms frame, so the picture never appears).
fn no_blank_window(events: &[(bool, u32)]) -> Result<(), String> {
    let mut last_del: Option<u32> = None;
    let mut prev_img: Option<u32> = None;
    for &(ev, id) in events {
        if ev {
            if let (Some(d), Some(p)) = (last_del, prev_img) {
                if d == p {
                    return Err(format!(
                        "image #{id} deleted the image id {p} it replaced — the \
                         displayed picture is removed before its replacement is \
                         complete: the real kitty window stays black (every \
                         frame must delete the buried id, alternating)"
                    ));
                }
            }
            prev_img = Some(id);
            last_del = None;
        } else {
            last_del = Some(id);
        }
    }
    Ok(())
}

/// On drop: ask the program to quit (q), then kill only what we spawned.
struct Guard(Arc<Mutex<Child>>, Arc<Mutex<ChildStdin>>);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.1.lock().unwrap().write_all(b"key 71\n");
        let _ = self.1.lock().unwrap().flush();
        let mut ch = self.0.lock().unwrap();
        for _ in 0..20 {
            if ch.try_wait().ok().flatten().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = ch.kill();
        let _ = ch.wait();
    }
}

#[test]
fn t6_kitty() {
    let bin = env!("CARGO_BIN_EXE_gb-cli");
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/libbet.gb");
    let py = concat!(env!("CARGO_MANIFEST_DIR"), "/../checks/t6_kitty_pty.py");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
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

    let mut child = Command::new("python3")
        .arg(py)
        .args([
            C1.to_string(),
            R1.to_string(),
            PW1.to_string(),
            PH1.to_string(),
            CELLW.to_string(),
            CELLH.to_string(),
        ])
        .arg(bin)
        .arg(rom)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn the pty proxy");
    let sin = Arc::new(Mutex::new(child.stdin.take().unwrap()));
    let child = Arc::new(Mutex::new(child));
    let out = child.lock().unwrap().stdout.take().unwrap();
    let pump = Arc::new(Mutex::new(Pump::new()));
    let pump_r = Arc::clone(&pump);
    let reader = std::thread::spawn(move || {
        let mut out = out;
        let mut carry: Vec<u8> = Vec::new();
        let mut chunk = vec![0u8; 1 << 16];
        loop {
            match out.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let mut buf = std::mem::take(&mut carry);
                    buf.extend_from_slice(&chunk[..n]);
                    let mut p = pump_r.lock().unwrap_or_else(|e| e.into_inner());
                    p.feed(&buf);
                    let cut = p.cut.take().unwrap_or(buf.len());
                    carry = buf[cut..].to_vec();
                }
            }
        }
    });
    let _guard = Guard(Arc::clone(&child), Arc::clone(&sin));

    let wait = |pred: &dyn Fn(&Pump) -> bool, timeout: Duration, why: &str| {
        let t0 = Instant::now();
        while t0.elapsed() < timeout {
            if pred(&pump.lock().unwrap()) {
                return;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(pred(&pump.lock().unwrap()), "{why}");
    };

    // The status line: the program is up and drawing.
    wait(
        &|p: &Pump| String::from_utf8_lossy(&p.tail[..]).contains("LIBBET"),
        Duration::from_secs(30),
        "no status line (LIBBET) within 30s",
    );
    // Enough frames to judge (libbet's screen is blank until ~f120), then
    // quit so the stream ends on a complete image.
    wait(
        &|p: &Pump| p.images >= 130,
        Duration::from_secs(90),
        "fewer than 130 complete images within 90s — the picture never appears",
    );
    {
        let mut s = sin.lock().unwrap();
        s.write_all(b"key 71\n").unwrap();
        s.flush().unwrap();
    }
    let t0 = Instant::now();
    let status = loop {
        match child.lock().unwrap().try_wait() {
            Ok(Some(st)) => break st,
            _ => {
                assert!(
                    t0.elapsed() < Duration::from_secs(10),
                    "q did not quit within 10s"
                );
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    };
    assert!(status.success(), "q exited with {status:?}, not 0");
    // The reader must have consumed the whole stream before judging.
    let _ = reader.join();

    let p = pump.lock().unwrap();
    assert_eq!(
        p.probes, 1,
        "detection did not settle once: {} probes",
        p.probes
    );
    if let Err(e) = cadence(&p.events) {
        panic!("the stream's delete+put cadence is wrong: {e}");
    }
    if let Err(e) = no_blank_window(&p.events) {
        panic!("{e}");
    }
    let (img_id, px) = p.last_img.clone().expect("no complete image");
    assert!(
        !blank(&px),
        "the picture area is blank — the picture never appears"
    );

    // The picture equals a headless --screenshot of the same frame count,
    // upscaled by the window's whole-number scale (exact, independent reader).
    let scale = (PW1 / 160).min(PH1 / 144);
    let frames = p.images;
    let shot = evid.join("t6_kitty.ref.png");
    let st = Command::new(bin)
        .args([
            "--headless",
            "--frames",
            &frames.to_string(),
            "--screenshot",
        ])
        .arg(&shot)
        .arg(rom)
        .status()
        .unwrap();
    assert!(st.success(), "the headless reference run failed");
    let file = std::fs::File::open(&shot).unwrap();
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (160, 144));
    let gray: Vec<(u8, u8, u8)> = match info.color_type {
        png::ColorType::Grayscale => buf.iter().map(|&g| (g, g, g)).collect(),
        png::ColorType::Rgb => buf.chunks(3).map(|c| (c[0], c[1], c[2])).collect(),
        other => panic!("unexpected screenshot color type {other:?}"),
    };
    let mut want = Vec::with_capacity(px.len());
    for row in gray.chunks(160) {
        for _ in 0..scale {
            for &(r, g, b) in row {
                for _ in 0..scale {
                    want.extend_from_slice(&[r, g, b]);
                }
            }
        }
    }
    if px != want {
        let n = px
            .chunks(3)
            .zip(want.chunks(3))
            .filter(|(a, b)| a != b)
            .count();
        panic!("picture {img_id} differs from the headless reference: {n} px");
    }
    let report = format!(
        "t6-kitty: ok — detection settled once, {frames} images each deleted \
         exactly once with the buried id (no blank window), picture {img_id} \
         non-blank and exact vs headless f{frames} at s={scale}, q clean"
    );
    drop(p);
    std::fs::write(evid.join("t6_kitty.txt"), format!("{report}\n")).unwrap();
    println!("{report}");
}
