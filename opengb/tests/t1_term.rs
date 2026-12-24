//! T1 — the picture a real terminal shows must equal the headless picture.
//! Drives the built opengb on a raw pty at 160x80 the way the reporter did
//! (one key at a time with pauses: wait the status line, watch the copyright
//! screen settle, Enter into the floor), captures the raw VT stream, parses
//! it in true VT order (SGR before glyph, \x1b[H homes), rebuilds the 160x144
//! shade image with terminal semantics (an unlit cell paints the CURRENT bg),
//! and compares it against a headless --screenshot reference of the same
//! frame count with checks/png.py cmp (exact values, independent reader; the
//! reference is the headless path, never our own capture).
//!
//! Red on the pre-fix term.rs: `screen_text` emits SGR only when the colour
//! changes and unlit cells emit none, so ' '/NBSP and the status line inherit
//! the previous bg — white cells render black (black bars over the copyright
//! screen, smeared text, garbled status). Green once every cell carries the
//! colours its glyph must paint.

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const COLS: usize = 160;
const ROWS: usize = 80;
const PICTURE_ROWS: usize = 72; // 72 terminal rows = 144 GB rows
type Rgb = (u8, u8, u8);
type Cell = Option<(char, Rgb, Rgb)>;
const SHADES: [Rgb; 4] = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)];
const WHITE: Rgb = (255, 255, 255);
const WHITE3: [u8; 3] = [255, 255, 255];
const BLACK3: [u8; 3] = [0, 0, 0];

fn shade_of(rgb: Rgb) -> u8 {
    SHADES.iter().position(|s| *s == rgb).unwrap_or(0) as u8
}

/// A 160x80 cell grid fed with the raw byte stream in true VT order.
#[derive(Default)]
struct VtScreen {
    grid: Vec<Vec<Cell>>,
    row: usize,
    col: usize,
    fg: Rgb,
    bg: Rgb,
    homes: usize,
}

impl VtScreen {
    fn new() -> VtScreen {
        VtScreen {
            grid: vec![vec![None; COLS]; ROWS],
            fg: WHITE,
            bg: WHITE,
            ..Default::default()
        }
    }

    fn feed(&mut self, data: &[u8]) {
        let mut i = 0;
        while i < data.len() {
            match data[i] {
                0x1b => {
                    if i + 1 < data.len() && data[i + 1] == b'[' {
                        let mut k = i + 2;
                        while k < data.len() && !(0x40..=0x7e).contains(&data[k]) {
                            k += 1;
                        }
                        let end = (k + 1).min(data.len());
                        self.csi(&data[i..end]);
                        i = end;
                    } else {
                        i += 2; // two-byte escape, not used by the stream
                    }
                }
                b'\r' => {
                    self.col = 0;
                    i += 1;
                }
                b'\n' => {
                    self.row = (self.row + 1) % ROWS;
                    i += 1;
                }
                _ => {
                    let ch = utf8_at(data, i);
                    let n = ch.len_utf8();
                    if self.col < COLS {
                        self.grid[self.row][self.col] = Some((ch, self.fg, self.bg));
                        self.col += 1;
                    }
                    i += n;
                }
            }
        }
    }

    fn csi(&mut self, seq: &[u8]) {
        if seq == b"\x1b[H" {
            self.row = 0;
            self.col = 0;
            self.homes += 1;
        } else if seq == b"\x1b[2J" {
            for r in self.grid.iter_mut() {
                for c in r.iter_mut() {
                    *c = None;
                }
            }
        } else if seq.last() == Some(&b'm') && seq.len() > 2 {
            // SGR truecolor: 38;2;r;g;b sets fg, 48;2;r;g;b sets bg.
            let params: Vec<&[u8]> = seq[2..seq.len() - 1].split(|b| *b == b';').collect();
            let mut j = 0;
            while j < params.len() {
                let extended = (params[j] == b"38" || params[j] == b"48")
                    && matches!(params.get(j + 1), Some(p) if *p == b"2")
                    && j + 5 <= params.len();
                if extended {
                    let rgb = (num(params[j + 2]), num(params[j + 3]), num(params[j + 4]));
                    if params[j] == b"38" {
                        self.fg = rgb;
                    } else {
                        self.bg = rgb;
                    }
                    j += 5;
                } else {
                    j += 1;
                }
            }
        }
    }

    /// 160x144 RGB, row-major (terminal row y paints GB rows 2y = top, 2y+1 =
    /// bottom): an unlit cell paints the current bg over both halves, a lit
    /// half paints fg over bg.
    fn image(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(COLS * 144 * 3);
        for row in self.grid.iter().take(PICTURE_ROWS) {
            let mut tops = Vec::with_capacity(COLS * 3);
            let mut bots = Vec::with_capacity(COLS * 3);
            for cell in row {
                let (ch, fg, bg) = cell.unwrap_or((' ', WHITE, WHITE));
                let (top, bot) = match ch {
                    ' ' | '\u{a0}' => (bg, bg),
                    '\u{2580}' => (fg, bg), // upper half block
                    '\u{2584}' => (bg, fg), // lower half block
                    _ => (fg, fg),          // full block
                };
                let t = SHADES[shade_of(top) as usize];
                let b = SHADES[shade_of(bot) as usize];
                tops.extend_from_slice(&[t.0, t.1, t.2]);
                bots.extend_from_slice(&[b.0, b.1, b.2]);
            }
            out.extend_from_slice(&tops);
            out.extend_from_slice(&bots);
        }
        out
    }
}

fn utf8_at(data: &[u8], i: usize) -> char {
    if data[i] < 0x80 {
        // ASCII is one byte: a 2-byte slice would swallow an ESC that
        // follows a space and corrupt the whole stream.
        return char::from(data[i]);
    }
    for ln in (2usize..=4).rev() {
        if let Ok(s) = std::str::from_utf8(&data[i..i + ln.min(data.len() - i)]) {
            if let Some(c) = s.chars().next() {
                return c;
            }
        }
    }
    '?'
}

fn num(p: &[u8]) -> u8 {
    std::str::from_utf8(p)
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0) as u8
}

fn blank(img: &[u8]) -> bool {
    img.chunks(3).all(|c| c == &img[0..3])
}

fn write_png(path: &std::path::Path, rgb: &[u8]) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), COLS as u32, 144);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(rgb).unwrap();
}

/// Read a PNG back as 160x144 RGB with the png decoder (independent reader).
fn read_png_rgb(path: &std::path::Path) -> Vec<u8> {
    let file = std::fs::File::open(path).unwrap();
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (COLS as u32, 144));
    let mut out = Vec::with_capacity(COLS * 144 * 3);
    match info.color_type {
        png::ColorType::Grayscale => {
            for &g in &buf {
                out.extend_from_slice(&[g, g, g]);
            }
        }
        png::ColorType::Rgb => out.extend_from_slice(&buf),
        other => panic!("unexpected screenshot color type {other:?}"),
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

#[test]
fn terminal_picture_equals_the_headless_picture() {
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

    // A raw pty at 160x80 (script(1) + stty), the game started under it.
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

    let wait = |pred: &dyn Fn(&[u8]) -> bool, timeout: Duration| {
        let t0 = Instant::now();
        while t0.elapsed() < timeout {
            if pred(&buf.lock().unwrap()) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        pred(&buf.lock().unwrap())
    };

    // The reporter's first pause: the status line (it carries the cart title).
    assert!(
        wait(
            &|b: &[u8]| b.windows(6).any(|w| w == b"LIBBET"),
            Duration::from_secs(30)
        ),
        "no status line (LIBBET) within 30s — terminal mode never started"
    );

    // Second pause: watch the copyright screen settle (two identical,
    // non-blank rebuilds 0.7 s apart) before judging it.
    let mut screen = VtScreen::new();
    let mut fed = 0usize;
    let mut prev: Option<Vec<u8>> = None;
    let mut verdict: Option<Vec<u8>> = None;
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(40) && verdict.is_none() {
        std::thread::sleep(Duration::from_millis(700));
        let snap = {
            let b = buf.lock().unwrap();
            let snap = b[fed.min(b.len())..].to_vec();
            fed = b.len();
            snap
        };
        screen.feed(&snap);
        let img = screen.image();
        if prev.as_deref() == Some(img.as_slice()) && !blank(&img) {
            verdict = Some(img.clone());
        }
        prev = Some(img);
    }
    let verdict = verdict.expect("the screen never settled on a picture within 40s");
    let frames = screen.homes; // one \x1b[H per redrawn frame
    assert!(frames > 0, "no frame redraws (\\x1b[H) seen");

    // The headless reference of the same frame count — never our own capture.
    let ours_path = evid.join("t1_term.png");
    let ref_path = evid.join("t1_term.ref.png");
    write_png(&ours_path, &verdict);
    let st = Command::new(bin)
        .args([
            "--headless",
            "--frames",
            &frames.to_string(),
            "--screenshot",
        ])
        .arg(&ref_path)
        .arg(rom)
        .status()
        .expect("run the headless reference");
    assert!(st.success(), "the headless reference run failed");

    // Exact compare with the independent reader (checks/png.py semantics).
    let cmp = Command::new("python3")
        .args([root.join("checks").join("png.py").to_str().unwrap(), "cmp"])
        .arg(&ours_path)
        .arg(&ref_path)
        .output()
        .expect("run png.py cmp");
    let cmp_out = String::from_utf8_lossy(&cmp.stdout).trim().to_string();

    // First divergent cell + the symptom's direction, for the NOTES trace.
    let ref_rgb = read_png_rgb(&ref_path);
    let mut first: Option<(usize, usize, Rgb, Rgb)> = None;
    let (mut n_diff, mut b_over_w, mut w_over_b) = (0usize, 0usize, 0usize);
    for i in (0..verdict.len()).step_by(3) {
        let (o, r) = (&verdict[i..i + 3], &ref_rgb[i..i + 3]);
        if o != r {
            n_diff += 1;
            if o == BLACK3 && r == WHITE3 {
                b_over_w += 1;
            } else if o == WHITE3 && r == BLACK3 {
                w_over_b += 1;
            }
            if first.is_none() {
                let p = i / 3;
                first = Some((p / COLS, p % COLS, (o[0], o[1], o[2]), (r[0], r[1], r[2])));
            }
        }
    }
    let report = format!(
        "frames={frames}\npng.py cmp: {cmp_out} (rc {})\nfirst divergent cell: {}\nblack-over-white px: {b_over_w}\nwhite-over-black px: {w_over_b}\ntotal diff px: {n_diff}",
        cmp.status.code().unwrap_or(-1),
        match first {
            Some((r, c, o, rr)) => format!("row {r} col {c}: terminal #{:02X}{:02X}{:02X} vs headless #{:02X}{:02X}{:02X}", o.0, o.1, o.2, rr.0, rr.1, rr.2),
            None => "none".to_string(),
        }
    );
    std::fs::write(evid.join("t1_term.txt"), format!("{report}\n")).unwrap();
    assert!(
        cmp.status.success() && cmp_out == "identical",
        "the terminal picture departs from the headless picture — T1 reproduced:\n{report}"
    );

    // The reporter's next step: Enter into the floor, one key at a time. The
    // boot screens advance on their own and Start is processed on a game
    // frame (QA saw the instructions screen at +3 s), so poll: the picture
    // must change within 15 s — the key reached the game.
    stdin.lock().unwrap().write_all(b"\r").unwrap();
    stdin.lock().unwrap().flush().unwrap();
    let mut play = VtScreen::new();
    let mut fed2 = buf.lock().unwrap().len();
    let mut changed = false;
    let t1 = Instant::now();
    while t1.elapsed() < Duration::from_secs(15) && !changed {
        std::thread::sleep(Duration::from_millis(500));
        let snap = {
            let b = buf.lock().unwrap();
            b[fed2.min(b.len())..].to_vec()
        };
        fed2 = buf.lock().unwrap().len();
        play.feed(&snap);
        changed = play.image() != verdict;
    }
    assert!(
        changed,
        "Enter never changed the picture within 15 s — the key never reached the game"
    );
}

/// T1b — the reproduction as a runnable check: `python3 checks/t1_repro.py`
/// must exist and exit 0 (it drives the same raw-pty flow and compares against
/// a headless reference). Red while the script is absent (pre-increment);
/// red again if the script's own verdict is non-zero.
#[test]
fn repro_script_runs_green() {
    let root = repo_root();
    let script = root.join("checks").join("t1_repro.py");
    assert!(
        script.is_file(),
        "checks/t1_repro.py is absent — the T1 reproduction is not a runnable check yet"
    );
    let st = Command::new("python3")
        .arg(&script)
        .current_dir(&root)
        .status()
        .expect("run python3 checks/t1_repro.py");
    assert!(
        st.success(),
        "checks/t1_repro.py exited non-zero (rc {})",
        st.code().unwrap_or(-1)
    );
}
