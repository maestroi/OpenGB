//! Window-fit fallback at the reporter's sizes (250x110, 180x80, 100x40):
//! every window shows the largest 160×72 half-block picture that fits,
//! centred, sampled by block average from a headless --screenshot of the
//! same frame count. 250x110 and 180x80 stay 1:1. 100x40 fills the short
//! window instead of dropping to an 80×36 darkest-block picture. Exact RGB,
//! no unpainted cells inside the picture, and a readable status row. The
//! headless run is the reference, never our own capture.

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Rgb = (u8, u8, u8);
type Cell = Option<(char, Rgb, Rgb)>;
const SHADES: [Rgb; 4] = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)];
const WHITE: Rgb = (255, 255, 255);

fn shade_of(rgb: Rgb) -> u8 {
    SHADES.iter().position(|s| *s == rgb).unwrap_or(0) as u8
}

/// The window-fit rule under test (what term.rs layout must implement):
/// 1:1 when 160×72 fits, otherwise the largest 160:72 picture in
/// cols × (rows-1). Returns (pic_cols, pic_rows, off_x) — pic_rows are
/// terminal rows (two GB rows each), off_x the centring margin.
fn fit_layout(cols: usize, rows: usize) -> (usize, usize, usize) {
    let avail = rows - 1;
    let (pw, pr) = if cols >= 160 && avail >= 72 {
        (160, 72)
    } else if cols * 72 <= avail * 160 {
        (cols, (cols * 72 / 160).max(1))
    } else {
        ((avail * 160 / 72).max(1).min(cols), avail)
    };
    (pw, pr, (cols - pw) / 2)
}

/// Block resample of a 160×144 RGB frame to pw × ph: average the source
/// block, unless at least 34% of it is dark, in which case keep the darkest
/// shade. 160×144 is the identity.
fn downscale_near(px: &[u8], pw: usize, ph: usize) -> Vec<u8> {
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
                    let i = (yy * 160 + xx) * 3;
                    let shade = shade_of((px[i], px[i + 1], px[i + 2]));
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

/// A cols×rows cell grid fed with the raw byte stream in true VT order.
#[derive(Default)]
struct VtScreen {
    cols: usize,
    rows: usize,
    grid: Vec<Vec<Cell>>,
    row: usize,
    col: usize,
    fg: Rgb,
    bg: Rgb,
    homes: usize,
}

impl VtScreen {
    fn new(cols: usize, rows: usize) -> VtScreen {
        VtScreen {
            cols,
            rows,
            grid: vec![vec![None; cols]; rows],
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
                    self.row = (self.row + 1) % self.rows;
                    i += 1;
                }
                _ => {
                    let ch = utf8_at(data, i);
                    let n = ch.len_utf8();
                    if self.col < self.cols {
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

    /// pw × 2·pr RGB of the picture region: cell row y paints GB rows 2y/2y+1;
    /// an unlit cell paints the current bg, a lit half paints fg over bg.
    fn image(&self, pw: usize, pr: usize, off_x: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(pw * pr * 6);
        for row in self.grid.iter().take(pr) {
            let mut tops = Vec::with_capacity(pw * 3);
            let mut bots = Vec::with_capacity(pw * 3);
            for cell in &row[off_x..off_x + pw] {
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

    /// Painted (Some) cells inside the picture region — the no-unpainted-cells
    /// rule: every cell of the picture carries its colours.
    fn painted_in(&self, pw: usize, pr: usize, off_x: usize) -> usize {
        self.grid
            .iter()
            .take(pr)
            .map(|row| {
                row[off_x..off_x + pw]
                    .iter()
                    .filter(|c| c.is_some())
                    .count()
            })
            .sum()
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

fn evid_dir() -> std::path::PathBuf {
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
    let dir = if std::path::Path::new(&git_dir).is_absolute() {
        std::path::PathBuf::from(git_dir)
    } else {
        root.join(&git_dir)
    }
    .join("openloop-evidence");
    std::fs::create_dir_all(&dir).unwrap();
    dir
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

/// Drive the real binary on a raw cols×rows pty, settle the copyright screen,
/// and compare the rebuilt picture region exactly against the headless
/// reference of the same frame count, block-average resampled to the
/// window-fit picture.
fn run_size(cols: usize, rows: usize) {
    let bin = env!("CARGO_BIN_EXE_opengb");
    let rom = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/libbet.gb");
    let evid = evid_dir();
    let (pw, pr, off_x) = fit_layout(cols, rows);
    let tag = format!("{cols}x{rows}");

    let cmd = format!("stty rows {rows} cols {cols}; exec '{bin}' '{rom}'");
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
    assert!(
        !wait(
            &|b: &[u8]| b.windows(9).any(|w| w == b"too small"),
            Duration::from_secs(2)
        ),
        "{tag}: the binary refused the terminal"
    );
    assert!(
        wait(
            &|b: &[u8]| b.windows(6).any(|w| w == b"LIBBET"),
            Duration::from_secs(30)
        ),
        "{tag}: no status line (LIBBET) within 30s"
    );

    // Watch the picture settle (two identical, non-blank rebuilds 0.7 s apart).
    let mut screen = VtScreen::new(cols, rows);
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
        let img = screen.image(pw, pr, off_x);
        if prev.as_deref() == Some(img.as_slice()) && !blank(&img) {
            verdict = Some(img.clone());
        }
        prev = Some(img);
    }
    let verdict = verdict
        .unwrap_or_else(|| panic!("{tag}: the screen never settled on a picture within 40s"));
    let frames = screen.homes;
    assert!(frames > 0, "{tag}: no frame redraws (\\x1b[H) seen");

    // The headless reference of the same frame count, block-average
    // resampled to the window-fit picture — never our own capture.
    let full_path = evid.join(format!("t2_sizes.{tag}.full.png"));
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
    assert!(st.success(), "{tag}: the headless reference run failed");
    let full = read_png_rgb(&full_path, 160, 144);
    let expect = downscale_near(&full, pw, pr * 2);
    assert_eq!(
        expect.len(),
        verdict.len(),
        "{tag}: reference is {pw}x{} ({} px), picture is {} px",
        pr * 2,
        expect.len() / 3,
        verdict.len() / 3
    );

    // Exact compare, first divergent pixel for the report.
    let mut first: Option<(usize, usize, Rgb, Rgb)> = None;
    let mut n_diff = 0usize;
    for p in 0..(pw * pr * 2) {
        let (o, r) = (&verdict[p * 3..p * 3 + 3], &expect[p * 3..p * 3 + 3]);
        if o != r {
            n_diff += 1;
            if first.is_none() {
                first = Some((p / pw, p % pw, (o[0], o[1], o[2]), (r[0], r[1], r[2])));
            }
        }
    }
    let report = format!(
        "frames={frames}\n{pw}x{} picture: diff {n_diff} px\nfirst divergent pixel: {}",
        pr * 2,
        match first {
            Some((y, x, o, r)) => format!(
                "row {y} col {x}: terminal #{:02X}{:02X}{:02X} vs headless #{:02X}{:02X}{:02X}",
                o.0, o.1, o.2, r.0, r.1, r.2
            ),
            None => "none".to_string(),
        }
    );
    write_png(
        &evid.join(format!("t2_sizes.{tag}.png")),
        &verdict,
        pw as u32,
        (pr * 2) as u32,
    );
    write_png(
        &evid.join(format!("t2_sizes.{tag}.ref.png")),
        &expect,
        pw as u32,
        (pr * 2) as u32,
    );
    std::fs::write(
        evid.join(format!("t2_sizes.{tag}.txt")),
        format!("{report}\n"),
    )
    .unwrap();
    assert_eq!(
        n_diff, 0,
        "{tag}: the picture departs from the window-fit downscale:\n{report}"
    );

    // No unpainted cells inside the picture; the status row carries the title.
    let painted = screen.painted_in(pw, pr, off_x);
    assert_eq!(
        painted,
        pw * pr,
        "{tag}: {painted}/{} picture cells painted",
        pw * pr
    );
    let status: String = screen.grid[pr]
        .iter()
        .filter_map(|c| c.map(|(ch, _, _)| ch))
        .collect();
    assert!(
        status.contains("LIBBET"),
        "{tag}: status row does not show the title: {status:?}"
    );
}

#[test]
fn size_250x110_window_fit() {
    run_size(250, 110);
}

#[test]
fn size_180x80_window_fit() {
    run_size(180, 80);
}

#[test]
fn size_100x40_window_fit() {
    run_size(100, 40);
}
