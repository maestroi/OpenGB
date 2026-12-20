//! T2 — scale-to-fit terminal picture (goal change: ACCEPTANCE M4 rewritten;
//! the ticket outranks GOAL's small-terminal one-line message). Drives the
//! built gb-cli on a raw pty at 80x40 the way the item's check does (wait the
//! status line, watch the picture settle), captures the raw VT stream, parses
//! it in true VT order (SGR before glyph, \x1b[H homes), rebuilds the scaled
//! picture (80x36 cells -> 80x72 GB pixels, half-block rule) and compares it,
//! exactly, against a headless --screenshot of the same frame count resampled
//! to 80x72 by averaging each source block and rounding to the nearest shade.
//! The headless path is the reference, never our own capture.
//!
//! Red on the pre-T2 binary: it prints "terminal too small: needs 160x73, got
//! 80x40" and exits — there is no picture to compare at all.

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const COLS: usize = 80;
const ROWS: usize = 40;
const PICTURE_ROWS: usize = 36; // 80x40 -> scale 1/2 -> 80 cells x 36 rows = 80x72 GB px
const PIC_COLS: usize = 80;
const PIC_ROWS: usize = 72;
type Rgb = (u8, u8, u8);
type Cell = Option<(char, Rgb, Rgb)>;
const SHADES: [Rgb; 4] = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)];
const WHITE: Rgb = (255, 255, 255);

fn shade_of(rgb: Rgb) -> u8 {
    SHADES.iter().position(|s| *s == rgb).unwrap_or(0) as u8
}

/// An 80x40 cell grid fed with the raw byte stream in true VT order.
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

    /// 80x72 RGB, row-major (cell row y paints GB rows 2y = top, 2y+1 =
    /// bottom): an unlit cell paints the current bg over both halves, a lit
    /// half paints fg over bg.
    fn image(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PIC_COLS * PIC_ROWS * 3);
        for row in self.grid.iter().take(PICTURE_ROWS) {
            let mut tops = Vec::with_capacity(PIC_COLS * 3);
            let mut bots = Vec::with_capacity(PIC_COLS * 3);
            for cell in row {
                let (ch, fg, bg) = cell.unwrap_or((' ', WHITE, WHITE));
                let (top, bot) = match ch {
                    ' ' | '\u{a0}' => (bg, bg),
                    '\u{2580}' => (fg, bg), // upper half block
                    '\u{2584}' => (bg, fg), // lower half block
                    _ => (fg, bg),          // full block: fg is the top shade, bg the bottom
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

/// The 80x40 scale rule: average the source block, unless at least 34% of it
/// is dark, in which case keep the darkest shade so text strokes stay dark.
fn downscale_2x2(px: &[u8]) -> Vec<u8> {
    let (pw, ph) = (PIC_COLS, PIC_ROWS);
    let mut out = vec![0u8; pw * ph * 3];
    for y in 0..ph {
        let y0 = y * 144 / ph;
        let y1 = (((y + 1) * 144).div_ceil(ph).max(y0 + 1)).min(144);
        for x in 0..pw {
            let x0 = x * 160 / pw;
            let x1 = (((x + 1) * 160).div_ceil(pw).max(x0 + 1)).min(160);
            let mut sum = 0u32;
            let mut n = 0u32;
            let mut dark = 0u32;
            let mut max_shade = 0u8;
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let shade = shade_of((
                        px[(yy * 160 + xx) * 3],
                        px[(yy * 160 + xx) * 3 + 1],
                        px[(yy * 160 + xx) * 3 + 2],
                    ));
                    sum += shade as u32;
                    n += 1;
                    if shade >= 2 {
                        dark += 1;
                    }
                    max_shade = max_shade.max(shade);
                }
            }
            let shade = if dark * 100 >= n * 34 {
                max_shade as usize
            } else {
                ((sum + n / 2) / n) as usize
            };
            let c = SHADES[shade];
            out[(y * pw + x) * 3..][..3].copy_from_slice(&[c.0, c.1, c.2]);
        }
    }
    out
}

fn write_png(path: &std::path::Path, rgb: &[u8], w: u32, h: u32) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(rgb).unwrap();
}

/// Read a PNG back as RGB with the png decoder (independent reader).
fn read_png_rgb(path: &std::path::Path, w: u32, h: u32) -> Vec<u8> {
    let file = std::fs::File::open(path).unwrap();
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (w, h));
    let mut out = Vec::with_capacity((w * h) as usize * 3);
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
fn small_terminal_draws_a_scaled_picture_of_the_headless_frame() {
    let bin = env!("CARGO_BIN_EXE_gb-cli");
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

    // A raw pty at 80x40 (script(1) + stty), the game started under it.
    let cmd = format!("stty rows 40 cols 80; exec '{bin}' '{rom}'");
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

    // The pre-T2 refusal is the red: the binary must draw, not name a size.
    assert!(
        !wait(
            &|b: &[u8]| b.windows(9).any(|w| w == b"too small"),
            Duration::from_secs(2)
        ),
        "the binary refused the 80x40 terminal: {}",
        String::from_utf8_lossy(&buf.lock().unwrap())
            .lines()
            .next()
            .unwrap_or("(no output)")
    );

    // The status line (it carries the cart title) — the picture is running.
    assert!(
        wait(
            &|b: &[u8]| b.windows(6).any(|w| w == b"LIBBET"),
            Duration::from_secs(30)
        ),
        "no status line (LIBBET) within 30s — terminal mode never started"
    );

    // Watch the picture settle (two identical, non-blank rebuilds 0.7 s apart).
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

    // Structure: 36 picture rows + the status row, each exactly 80 painted
    // cells (every cell carries its colours — the T1 rule); the status row
    // shows the title.
    for (i, row) in screen.grid.iter().enumerate().take(PICTURE_ROWS + 1) {
        let n = row.iter().filter(|c| c.is_some()).count();
        assert_eq!(n, COLS, "row {i} has {n} painted cells, expected {COLS}");
    }
    let status: String = screen.grid[PICTURE_ROWS]
        .iter()
        .filter_map(|c| c.map(|(ch, _, _)| ch))
        .collect();
    assert!(
        status.contains("LIBBET"),
        "status row does not show the title: {status:?}"
    );

    // The headless reference of the same frame count, downscaled by the
    // documented rule — never our own capture.
    let ours_path = evid.join("t2_scale.png");
    let ref_path = evid.join("t2_scale.ref.png");
    write_png(&ours_path, &verdict, PIC_COLS as u32, PIC_ROWS as u32);
    let full_path = evid.join("t2_scale.full.png");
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
    let full = read_png_rgb(&full_path, 160, 144);
    let expect = downscale_2x2(&full);
    write_png(&ref_path, &expect, PIC_COLS as u32, PIC_ROWS as u32);

    // Exact compare, first divergent pixel for the report.
    let mut first: Option<(usize, usize, Rgb, Rgb)> = None;
    let mut n_diff = 0usize;
    for p in 0..(PIC_COLS * PIC_ROWS) {
        let (o, r) = (&verdict[p * 3..p * 3 + 3], &expect[p * 3..p * 3 + 3]);
        if o != r {
            n_diff += 1;
            if first.is_none() {
                first = Some((
                    p / PIC_COLS,
                    p % PIC_COLS,
                    (o[0], o[1], o[2]),
                    (r[0], r[1], r[2]),
                ));
            }
        }
    }
    let report = format!(
        "frames={frames}\n80x72 image vs headless block-average screenshot: diff {n_diff} px\nfirst divergent pixel: {}",
        match first {
            Some((y, x, o, r)) => format!("row {y} col {x}: terminal #{:02X}{:02X}{:02X} vs headless #{:02X}{:02X}{:02X}", o.0, o.1, o.2, r.0, r.1, r.2),
            None => "none".to_string(),
        }
    );
    std::fs::write(evid.join("t2_scale.txt"), format!("{report}\n")).unwrap();
    assert_eq!(
        n_diff, 0,
        "the 80x40 picture departs from the scaled headless picture:\n{report}"
    );
}
