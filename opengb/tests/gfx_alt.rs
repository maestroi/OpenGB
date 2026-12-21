//! T3 — the sixel + iTerm2 + fallback rungs. When the kitty APC G probe is
//! not answered: a terminal answering the documented sixel query (DA1 — DEC
//! graphics terminals answer Primary DA with level code 4, "Sixel graphics",
//! per xterm's control-sequence reference) must get sixel data for the
//! framebuffer; an iTerm2 answering Feature Reporting (`OSC 1337;Capabilities`
//! → `Capabilities=<codes>`, FILE advertised as `F` per the feature-reporting
//! spec) must get OSC 1337 `File=` image data; a plain pty (nothing answered)
//! keeps the half-block path. Each rung's payload is decoded by this test and
//! compared against a headless --screenshot of the same frame count — the
//! headless run is the reference, never our own capture.
//!
//! Red on the pre-increment binary: it never sends the sixel DA1 re-query and
//! never sends `1337;Capabilities`, so the sixel/iTerm waits fail; the plain
//! pty test is the regression guard and passes before and after.

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Rgb = (u8, u8, u8);
const SHADES: [Rgb; 4] = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)];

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

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn evid_dir() -> std::path::PathBuf {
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
    evid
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

/// A raw pty (script(1) + stty) running the real binary on the real ROM, with
/// a reader thread filling a shared buffer. Returns (stdin, buffer, guard).
type SpawnedPty = (Arc<Mutex<ChildStdin>>, Arc<Mutex<Vec<u8>>>, Guard);
fn spawn_pty() -> SpawnedPty {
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
    (
        Arc::clone(&stdin),
        buf,
        Guard(Some(child), Some(Arc::clone(&stdin))),
    )
}

fn wait(buf: &Arc<Mutex<Vec<u8>>>, pred: &dyn Fn(&[u8]) -> bool, timeout: Duration) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < timeout {
        if pred(&buf.lock().unwrap()) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    pred(&buf.lock().unwrap())
}

/// The headless --screenshot of `frames` frames as RGB (png decoder = an
/// independent reader); the headless run is the reference, never our capture.
fn headless_rgb(frames: usize, tmp: &str) -> Vec<Rgb> {
    let bin = env!("CARGO_BIN_EXE_opengb");
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/libbet.gb");
    let path = std::env::temp_dir().join(tmp);
    let st = Command::new(bin)
        .args([
            "--headless",
            "--frames",
            &frames.to_string(),
            "--screenshot",
        ])
        .arg(&path)
        .arg(rom)
        .status()
        .expect("run the headless reference");
    assert!(st.success(), "the headless reference run failed");
    let file = std::fs::File::open(&path).unwrap();
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (160, 144));
    match info.color_type {
        png::ColorType::Grayscale => buf.iter().map(|&g| (g, g, g)).collect(),
        png::ColorType::Rgb => buf.chunks(3).map(|c| (c[0], c[1], c[2])).collect(),
        other => panic!("unexpected screenshot color type {other:?}"),
    }
}

fn diff_report(got: &[Rgb], want: &[Rgb], w: usize) -> (usize, String) {
    let mut first: Option<(usize, usize, Rgb, Rgb)> = None;
    let mut n = 0usize;
    for p in 0..got.len() / 3 {
        if got[p * 3..p * 3 + 3] != want[p * 3..p * 3 + 3] {
            n += 1;
            if first.is_none() {
                first = Some((p / w, p % w, got[p * 3], want[p * 3]));
            }
        }
    }
    let s = match first {
        Some((y, x, o, r)) => format!(
            "row {y} col {x}: terminal #{:02X}{:02X}{:02X} vs headless #{:02X}{:02X}{:02X}",
            o.0, o.1, o.2, r.0, r.1, r.2
        ),
        None => "none".to_string(),
    };
    (n, s)
}

/// The complete DCS sixel images in the buffer, as (start, end) byte ranges.
fn sixel_images(buf: &[u8]) -> Vec<(usize, usize)> {
    let opens: Vec<usize> = buf
        .windows(3)
        .enumerate()
        .filter(|(_, w)| w == b"\x1bPq")
        .map(|(i, _)| i)
        .collect();
    let mut out = Vec::new();
    for (k, &s) in opens.iter().enumerate() {
        let Some(p) = buf[s + 3..].windows(2).position(|w| w == b"\x1b\\") else {
            continue;
        };
        let e = s + 3 + p + 2;
        let next = opens.get(k + 1).copied().unwrap_or(buf.len());
        if e <= next {
            out.push((s, e));
        }
    }
    out
}

/// Decode the newest complete sixel image: (registers as percent triples,
/// per-pixel register index with u16::MAX where no register claimed it).
/// Sixel convention (libsixel's encoder): bit i of a sixel character is the
/// i-th row of its 6-row band, i = 0 the top row.
type SixelDecode = (Vec<(u8, u8, u8)>, Vec<u16>);
fn decode_sixel(buf: &[u8]) -> Option<SixelDecode> {
    let (s, e) = *sixel_images(buf).last()?;
    let body = &buf[s + 3..e - 2];
    let mut regs: Vec<(u8, u8, u8)> = Vec::new();
    let mut i = body.iter().position(|&c| c == b'#')?;
    while i < body.len() && body[i] == b'#' {
        let mut j = i + 1;
        let mut n = 0usize;
        while j < body.len() && body[j].is_ascii_digit() {
            n = n * 10 + (body[j] - b'0') as usize;
            j += 1;
        }
        if !body[j..].starts_with(b";2;") || n != regs.len() {
            break; // not a definition (a data-side #N select): stop here
        }
        j += 3;
        let mut vals = [0u8; 3];
        let mut ok = true;
        for (k, v) in vals.iter_mut().enumerate() {
            let mut x = 0u32;
            let mut any = false;
            while j < body.len() && body[j].is_ascii_digit() {
                x = x * 10 + (body[j] - b'0') as u32;
                j += 1;
                any = true;
            }
            if !any {
                ok = false;
                break;
            }
            *v = x as u8;
            if k < 2 {
                if body.get(j) == Some(&b';') {
                    j += 1;
                } else {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            break;
        }
        if j < body.len() && body[j] != b'#' {
            break; // definitions end: data follows
        }
        regs.push((vals[0], vals[1], vals[2]));
        i = j;
    }
    let mut pix = vec![u16::MAX; 160 * 144];
    let mut reg = 0usize;
    let mut row = 0usize;
    let mut col = 0usize;
    let mut p = i;
    while p < body.len() {
        let c = body[p];
        if (63..=126).contains(&c) {
            emit(&mut pix, reg, row, col, c - 63, 1);
            col += 1;
            p += 1;
        } else if c == b'!' {
            p += 1;
            let mut n = 0usize;
            while p < body.len() && body[p].is_ascii_digit() {
                n = n * 10 + (body[p] - b'0') as usize;
                p += 1;
            }
            if p < body.len() && (63..=126).contains(&body[p]) {
                emit(&mut pix, reg, row, col, body[p] - 63, n);
                col += n;
                p += 1;
            }
        } else if c == b'#' {
            p += 1;
            let mut n = 0usize;
            while p < body.len() && body[p].is_ascii_digit() {
                n = n * 10 + (body[p] - b'0') as usize;
                p += 1;
            }
            reg = n;
        } else if c == b'$' {
            col = 0; // CR: the next register overprints this band from col 0
            p += 1;
        } else if c == b'-' {
            row += 6;
            col = 0;
            p += 1;
        } else {
            p += 1;
        }
    }
    Some((regs, pix))
}

fn emit(pix: &mut [u16], reg: usize, row: usize, col: usize, v: u8, cnt: usize) {
    for b in 0..6 {
        if (v >> b) & 1 == 0 {
            continue;
        }
        let y = row + b;
        if y >= 144 {
            continue;
        }
        for c in 0..cnt {
            let x = col + c;
            if x < 160 {
                pix[y * 160 + x] = reg as u16;
            }
        }
    }
}

/// The register index whose percent triple maps to shade `s` within Sixel's
/// 1% quantization (rgb = pct * 255 / 100, the documented RGB-intensity form).
fn reg_of(regs: &[(u8, u8, u8)], s: usize) -> Option<usize> {
    let (sr, sg, sb) = SHADES[s];
    let near = |d: u8, v: u32| (d as i32 - v as i32).abs() <= 1;
    regs.iter().position(|&(pr, pg, pb)| {
        near(sr, pr as u32 * 255 / 100)
            && near(sg, pg as u32 * 255 / 100)
            && near(sb, pb as u32 * 255 / 100)
    })
}

fn gray_to_shade(g: u8) -> usize {
    [255u8, 170, 85, 0]
        .iter()
        .position(|&s| s == g)
        .unwrap_or_else(|| panic!("screenshot gray {g} is not one of the four shades"))
}

/// Walk the complete `OSC 1337;File=` sequences (args, base64 payload).
fn osc_files(buf: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = buf[i..].windows(5).position(|w| w == b"File=") {
        let s = i + p + 5;
        let Some(colon) = buf[s..].iter().position(|&c| c == b':') else {
            i = s; // the colon has not arrived yet
            continue;
        };
        let args = buf[s..s + colon].to_vec();
        let rest = &buf[s + colon + 1..];
        let Some(bel) = rest.iter().position(|&c| c == 7) else {
            i = s; // the BEL has not arrived yet
            continue;
        };
        out.push((args, rest[..bel].to_vec()));
        i = s + colon + 1 + bel + 1;
    }
    out
}

/// The iTerm payload decoded as a 160x144 RGB image (png crate = independent
/// reader), with the sequence's declared size checked against the payload.
fn decode_osc_file(args: &[u8], payload: &[u8]) -> Vec<Rgb> {
    let size = args
        .split(|&c| c == b';')
        .find(|a| a.starts_with(b"size="))
        .and_then(|a| {
            std::str::from_utf8(&a[5..])
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
        });
    let data = b64_decode(payload);
    assert_eq!(
        size,
        Some(data.len()),
        "File= size disagrees with the payload"
    );
    let mut reader = png::Decoder::new(std::io::Cursor::new(data))
        .read_info()
        .unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (160, 144));
    assert_eq!(info.color_type, png::ColorType::Rgb);
    buf.chunks(3).map(|c| (c[0], c[1], c[2])).collect()
}

#[test]
fn sixel_query_answered_gets_sixel_frames_matching_headless() {
    let (stdin, buf, _guard) = spawn_pty();
    let send = |bytes: &[u8]| stdin.lock().unwrap().write_all(bytes).unwrap();
    let da_sixel = b"\x1b[?62;1;2;4;6;8;9;15;22c"; // DA1 answer, level 4 = Sixel graphics
    assert!(
        wait(
            &buf,
            &|b: &[u8]| count(b, b"a=q,") > 0,
            Duration::from_secs(15)
        ),
        "the binary never sent the documented probe (APC query action a=q)"
    );
    // The APC probe goes UNANSWERED (the rung's premise). Answer its DA1 with
    // a sixel DA, then answer the product's own sixel query (a second DA1).
    assert!(
        wait(
            &buf,
            &|b: &[u8]| count(b, b"\x1b[c") > 0,
            Duration::from_secs(15)
        ),
        "no DA1 after the APC probe"
    );
    send(da_sixel);
    assert!(
        wait(
            &buf,
            &|b: &[u8]| count(b, b"\x1b[c") >= 2,
            Duration::from_secs(15)
        ),
        "the binary never re-queried DA1 after the unanswered APC probe — no sixel query"
    );
    send(da_sixel);
    assert!(
        wait(
            &buf,
            &{ move |b: &[u8]| sixel_images(b).len() >= 150 },
            Duration::from_secs(120)
        ),
        "the sixel query was answered but fewer than 150 complete DCS sixel images arrived"
    );
    let snap = buf.lock().unwrap();
    let frames = sixel_images(&snap).len();
    let (regs, pix) = decode_sixel(&snap).expect("complete sixel image");
    assert!(
        !pix.contains(&u16::MAX),
        "decoded pixels left unclaimed — the sixel stream is malformed"
    );
    // The four registers must map (within Sixel's 1% quantization) onto the
    // four GOAL shades, bijectively.
    let map: Vec<usize> = (0..4)
        .map(|s| reg_of(&regs, s).unwrap_or_else(|| panic!("no register maps to shade {s}")))
        .collect();
    assert!(
        map.iter().collect::<std::collections::HashSet<_>>().len() == 4,
        "the four registers do not map onto the four shades bijectively: {map:?}"
    );
    // The decoded picture as shades, vs the headless reference of the same
    // frame count (the outside reference, never our own capture).
    let mut got = Vec::with_capacity(160 * 144);
    for &p in &pix {
        let s = (0..4)
            .find(|&s| map[s] == p as usize)
            .unwrap_or_else(|| panic!("pixel claimed by no mapped register"));
        got.push(SHADES[s]);
    }
    let ref_rgb = headless_rgb(frames, "gfx_alt_sixel.full.png");
    let want: Vec<Rgb> = ref_rgb
        .iter()
        .map(|&(g, _, _)| SHADES[gray_to_shade(g)])
        .collect();
    assert!(
        !got.iter().all(|c| *c == got[0]),
        "the judged frame is blank — the compare would prove nothing"
    );
    let evid = evid_dir();
    write_png(&evid.join("gfx_alt_sixel.png"), &flatten(&got), 160, 144);
    write_png(
        &evid.join("gfx_alt_sixel.ref.png"),
        &flatten(&want),
        160,
        144,
    );
    let (n, first) = diff_report(&got, &want, 160);
    let report = format!("frames={frames}\n160x146 sixel picture vs headless screenshot: {n} px differ (shade map, exact)\nfirst divergent pixel: {first}");
    std::fs::write(evid.join("gfx_alt_sixel.txt"), format!("{report}\n")).unwrap();
    assert_eq!(
        n, 0,
        "the sixel picture departs from the headless picture:\n{report}"
    );
}

fn flatten(v: &[Rgb]) -> Vec<u8> {
    v.iter().flat_map(|&(r, g, b)| [r, g, b]).collect()
}

#[test]
fn iterm_capabilities_gets_osc1337_frames_matching_headless() {
    let (stdin, buf, _guard) = spawn_pty();
    let send = |bytes: &[u8]| stdin.lock().unwrap().write_all(bytes).unwrap();
    assert!(
        wait(
            &buf,
            &|b: &[u8]| count(b, b"a=q,") > 0,
            Duration::from_secs(15)
        ),
        "the binary never sent the documented probe (APC query action a=q)"
    );
    // The APC probe is unanswered; no DA1 answer either (the harness answers
    // neither sixel nor DA1) — the product must reach Feature Reporting.
    assert!(
        wait(
            &buf,
            &|b: &[u8]| count(b, b"1337;Capabilities") > 0,
            Duration::from_secs(15)
        ),
        "the binary never asked iTerm2 Feature Reporting after the unanswered probe — no iTerm detection"
    );
    // FeatureString "MUF" = MOUSE + UNICODE_BASIC + F (the FILE code, per the
    // feature-reporting spec's code table; the spec lists FOCUS_REPORTING as
    // F too, so F answers for either).
    send(b"\x1b]1337;Capabilities=MUF\x07");
    assert!(
        wait(
            &buf,
            &{ move |b: &[u8]| count(b, b"File=") >= 150 },
            Duration::from_secs(120)
        ),
        "Feature Reporting answered FILE but fewer than 150 OSC 1337 File= images arrived"
    );
    let snap = buf.lock().unwrap();
    let files = osc_files(&snap);
    let frames = files.len();
    let (args, payload) = files.last().expect("complete File= sequence");
    let got = decode_osc_file(args, payload);
    assert!(
        !got.iter().all(|c| *c == got[0]),
        "the judged frame is blank — the compare would prove nothing"
    );
    let ref_rgb = headless_rgb(frames, "gfx_alt_iterm.full.png");
    let evid = evid_dir();
    write_png(&evid.join("gfx_alt_iterm.png"), &flatten(&got), 160, 144);
    write_png(
        &evid.join("gfx_alt_iterm.ref.png"),
        &flatten(&ref_rgb),
        160,
        144,
    );
    let (n, first) = diff_report(&got, &ref_rgb, 160);
    let report = format!("frames={frames}\n160x144 OSC 1337 PNG vs headless screenshot: {n} px differ (exact)\nfirst divergent pixel: {first}");
    std::fs::write(evid.join("gfx_alt_iterm.txt"), format!("{report}\n")).unwrap();
    assert_eq!(
        n, 0,
        "the iTerm picture departs from the headless picture:\n{report}"
    );
}

#[test]
fn plain_pty_keeps_the_half_block_path() {
    let (_stdin, buf, _guard) = spawn_pty();
    // A plain pty answers nothing: the product must fall back to half-blocks.
    assert!(
        wait(&buf, &|b: &[u8]| b.contains(&0xe2), Duration::from_secs(30)),
        "a plain pty got no picture at all"
    );
    let b = buf.lock().unwrap();
    assert_eq!(
        count(&b, b"\x1b_Ga=T"),
        0,
        "kitty image chunks on a terminal that never answered the probe"
    );
    assert_eq!(
        count(&b, b"\x1bPq"),
        0,
        "sixel data on a terminal that never answered the sixel query"
    );
    assert_eq!(
        count(&b, b"1337;File="),
        0,
        "iTerm inline images on a terminal that never answered Feature Reporting"
    );
}
