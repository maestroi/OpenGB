//! T4 — the kitty path's stream geometry (urgent reopen: the whole picture
//! strobes while the game runs). t4_strobe drives the real binary on a raw pty
//! that answers the kitty probe the way kitty does (checks/t4_kitty_pty.py:
//! APC `a=q` + DA1, CSI 14t pixel size, CSI 16t cell size), one key at a time
//! with pauses (wait the status line, Enter into the floor), and judges the
//! raw stream's geometry, not just pixels: exactly one full-screen clear for
//! the whole run (entry only — a per-frame clear is the strobe) and every
//! frame a single kitty put with the previous image deleted exactly once (no
//! accumulation).
//!
//! Red on the current tree: the frame path sends no delete with its frames
//! ("image #1 arrived with 0 deletes before it").

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const CELLW: usize = 8; // the cell the pty answers (CSI 16t)
const CELLH: usize = 16;
const C1: usize = 160; // window: cols, rows
const R1: usize = 80;
const PW1: usize = 1280; // pixel window answered to CSI 14t
const PH1: usize = 1280;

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

fn blank(px: &[u8]) -> bool {
    px.chunks(3).all(|c| c == &px[0..3])
}

/// An image being received: decoded pixels.
struct ImgAcc {
    px: Vec<u8>,
}

/// The stream parser: true VT order (cursor, clears, glyphs) plus the kitty
/// APC commands (delete `a=d`, transmit `a=T`) — everything is judged from
/// the raw bytes the binary writes, never from our own screen state.
struct Pump {
    clears: usize,
    alt_exit: usize,
    events: Vec<bool>, // stream order: true = complete image, false = delete
    images: usize,
    sample: Option<(Vec<u8>, Instant)>, // settle throttle: last sample
    settle: Option<(Vec<u8>, usize)>,   // sticky: pixels + frame count
    last_img: Option<(usize, usize, Vec<u8>)>,
    tail: Vec<u8>,      // recent raw bytes (the status-line wait)
    cut: Option<usize>, // where a cut sequence resumes next feed
    img_acc: Option<ImgAcc>,
}

impl Pump {
    fn new() -> Pump {
        Pump {
            clears: 0,
            alt_exit: 0,
            events: Vec::new(),
            images: 0,
            sample: None,
            settle: None,
            last_img: None,
            tail: Vec::new(),
            cut: None,
            img_acc: None,
        }
    }

    fn feed(&mut self, data: &[u8]) {
        self.cut = None;
        let mut i = 0;
        while i < data.len() {
            // the next ESC starts a sequence; everything before it is text
            let esc = match data[i..].iter().position(|&b| b == 0x1b) {
                None => break, // plain text: no grid needed, only the tail
                Some(off) => i + off,
            };
            i = esc;
            // fewer than three bytes left (ESC + two): resume here next feed
            if i + 2 >= data.len() {
                self.cut = Some(i);
                break;
            }
            match data[i + 1] {
                b'_' => {
                    // APC (the graphics protocol's \x1b_G ... \x1b\\): the
                    // opener is three bytes, so control data and payload
                    // start at i+3; the payload is base64, so the first ST
                    // is its terminator
                    match data[i + 3..].windows(2).position(|w| w == b"\x1b\\") {
                        None => {
                            self.cut = Some(i); // cut mid-APC: resume at the ESC
                            break;
                        }
                        Some(so) => {
                            self.end_apc(&data[i + 3..i + 3 + so]);
                            i += 3 + so + 2;
                        }
                    }
                }
                b'[' => {
                    // CSI: params then a final byte 0x40..=0x7e
                    match data[i + 2..]
                        .iter()
                        .position(|&b| (0x40..=0x7e).contains(&b))
                    {
                        None => {
                            self.cut = Some(i); // cut mid-CSI: resume at the ESC
                            break;
                        }
                        Some(fo) => {
                            self.csi(&data[i + 2..i + 2 + fo], data[i + 2 + fo]);
                            i += 2 + fo + 1;
                        }
                    }
                }
                _ => i += 2, // two-byte escape: skip
            }
        }
        self.tail.extend_from_slice(data);
        if self.tail.len() > 4096 {
            self.tail.drain(..self.tail.len() - 4096);
        }
    }

    fn csi(&mut self, params: &[u8], final_b: u8) {
        match final_b {
            b'J' if params.is_empty() || params == b"2" || params == b"0" => {
                self.clears += 1;
            }
            b'l' if params.starts_with(b"?1049") => self.alt_exit += 1,
            _ => {}
        }
    }

    /// One complete APC graphics command: a delete (a=d — no payload) or an
    /// image chunk (a=T: control data before the first `;`, base64 after).
    fn end_apc(&mut self, raw: &[u8]) {
        let (ctrl, payload) = match raw.iter().position(|&b| b == b';') {
            Some(p) => (&raw[..p], &raw[p + 1..]),
            None => (raw, &[][..]),
        };
        let mut action = 0u8;
        let mut m0 = false;
        for kv in ctrl.split(|&b| b == b',') {
            if kv.len() < 3 {
                continue;
            }
            let (k, val) = (kv[0], &kv[2..]);
            match k {
                b'a' => action = val[0],
                b'm' => m0 = val == b"0",
                _ => {}
            }
        }
        if action == b'd' {
            // delete: exactly one per frame in a correct stream; an upload in
            // flight is aborted by a delete (the protocol's rule)
            self.img_acc = None;
            self.events.push(false);
            return;
        }
        // a=T starts an image; a continuation chunk carries only m (no action)
        if action != b'T' && !(action == 0 && self.img_acc.is_some()) {
            return; // the probe (a=q) and anything else: not a frame
        }
        if self.img_acc.is_none() {
            self.img_acc = Some(ImgAcc { px: Vec::new() });
        }
        let Some(acc) = self.img_acc.as_mut() else {
            return;
        };
        acc.px.extend_from_slice(&b64_decode(payload));
        if !m0 {
            return; // more chunks follow
        }
        // complete image
        let px = self.img_acc.take().unwrap().px;
        self.images += 1;
        self.events.push(true);
        self.last_img = Some((0, 0, px.clone()));
        // settle: two non-blank pictures >= 0.5 s apart, identical
        let now = Instant::now();
        let prev = self.sample.take();
        let due = prev
            .as_ref()
            .map(|(_, t)| now.duration_since(*t) >= Duration::from_millis(500))
            .unwrap_or(true);
        if due {
            if self.settle.is_none() {
                if let Some((ppx, _)) = &prev {
                    if *ppx == px && !blank(&px) {
                        self.settle = Some((px.clone(), self.images));
                    }
                }
            }
            self.sample = Some((px, now));
        } else {
            self.sample = prev;
        }
    }
}

/// Every image must be preceded by exactly one delete of the previous image.
fn cadence(events: &[bool]) -> Result<(), String> {
    let mut dels = 0;
    for (n, &ev) in events.iter().enumerate() {
        if ev {
            if dels != 1 {
                return Err(format!(
                    "image #{} arrived with {dels} deletes before it — the previous \
                     image is not deleted exactly once ({} images, {} deletes)",
                    n + 1,
                    events.iter().filter(|e| **e).count(),
                    events.iter().filter(|e| !**e).count()
                ));
            }
            dels = 0;
        } else {
            dels += 1;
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
fn t4_strobe() {
    let bin = env!("CARGO_BIN_EXE_opengb");
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/libbet.gb");
    let py = concat!(env!("CARGO_MANIFEST_DIR"), "/../checks/t4_kitty_pty.py");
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
    {
        let pump = Arc::clone(&pump);
        std::thread::spawn(move || {
            let mut out = out;
            let mut carry: Vec<u8> = Vec::new();
            let mut chunk = vec![0u8; 1 << 16];
            loop {
                match out.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let mut buf = std::mem::take(&mut carry);
                        buf.extend_from_slice(&chunk[..n]);
                        let mut p = pump.lock().unwrap_or_else(|e| e.into_inner());
                        p.feed(&buf);
                        let cut = p.cut.take().unwrap_or(buf.len());
                        carry = buf[cut..].to_vec();
                    }
                }
            }
        });
    }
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
    let send = |line: &str| {
        let mut s = sin.lock().unwrap();
        s.write_all(line.as_bytes()).unwrap();
        s.write_all(b"\n").unwrap();
        s.flush().unwrap();
    };

    // 1. The reporter's first pause: the status line (it carries the title).
    {
        let t0 = Instant::now();
        loop {
            {
                let p = pump.lock().unwrap();
                if String::from_utf8_lossy(&p.tail[..]).contains("LIBBET") {
                    break;
                }
                if t0.elapsed() > Duration::from_secs(30) {
                    panic!(
                        "no status line (LIBBET) within 30s: images={}, tail={:?}",
                        p.images,
                        String::from_utf8_lossy(&p.tail[..p.tail.len().min(80)])
                    );
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    // 2. Watch the title settle (the game is running and drawing).
    {
        let t0 = Instant::now();
        loop {
            {
                let p = pump.lock().unwrap();
                if p.settle.is_some() {
                    break;
                }
                if t0.elapsed() > Duration::from_secs(60) {
                    panic!(
                        "the picture never settled within 60s: images={}, events={} (img/del), \
                         tail={:?}",
                        p.images,
                        p.events.len(),
                        String::from_utf8_lossy(&p.tail[..p.tail.len().min(40)])
                    );
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    let (settled_px, settled_n) = pump.lock().unwrap().settle.clone().unwrap();
    assert!(
        !blank(&settled_px),
        "the settled picture is blank — the compare proves nothing"
    );

    // 3. One key at a time with pauses: Enter into the floor; it must
    // react. The settle above can land on the boot/copyright screen
    // (Libbet's first frames are static and Start is ignored there —
    // the game advances on its own), so first wait for the picture to
    // leave the settled phase, then judge Enter from the next phase.
    wait(
        &|p: &Pump| {
            p.last_img
                .as_ref()
                .map(|(_, _, px)| !blank(px) && *px != settled_px)
                .unwrap_or(false)
        },
        Duration::from_secs(60),
        "the picture never left the settled boot phase — the game is not advancing",
    );
    let phase_px = pump
        .lock()
        .unwrap()
        .last_img
        .as_ref()
        .map(|(_, _, px)| px.clone())
        .expect("no image after the boot phase");
    send("key 0d");
    wait(
        &|p: &Pump| {
            p.last_img
                .as_ref()
                .map(|(_, _, px)| !blank(px) && *px != phase_px)
                .unwrap_or(false)
        },
        Duration::from_secs(15),
        "the picture did not change after Enter (Start) — the key never reached the floor",
    );
    std::thread::sleep(Duration::from_millis(500));

    // 4. The strobe judgment on the whole run's raw stream: exactly one
    //    full-screen clear (entry only) and every image preceded by exactly
    //    one delete of the previous image.
    let p = pump.lock().unwrap();
    if let Err(e) = cadence(&p.events) {
        panic!("the stream's delete+put cadence is wrong: {e}");
    }
    assert_eq!(
        p.clears, 1,
        "{} full-screen clears for the whole run — a per-frame clear is the strobe \
         (entry only: exactly one)",
        p.clears
    );
    let report = format!(
        "t4-strobe: ok — settled at {settled_n} frames, Enter reached the floor, \
         {} images each deleted exactly once, {} full-screen clear total (entry only), \
         q clean",
        p.images, p.clears,
    );
    drop(p);

    // 5. q quits clean.
    send("key 71");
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
    assert!(
        pump.lock().unwrap().alt_exit >= 1,
        "no alternate-screen exit — the terminal was not restored"
    );

    std::fs::write(evid.join("t4_strobe.txt"), format!("{report}\n")).unwrap();
    println!("{report}");
}
