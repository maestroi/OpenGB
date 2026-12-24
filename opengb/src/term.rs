//! term.rs — the terminal frontend (M4 + T2 + T3): raw mode, the picture drawn
//! with half-block characters (two Game Boy rows per terminal row) at a
//! whole-number scale that fits the window, centred (1:1 at ≥160×73 — T2's
//! goal change replaces the old one-line "needs 160×73" refusal; T2's reopen
//! uses integer scales s ∈ {1,2,4,8}, each dividing 160 and 72 evenly, so
//! every output block is the same size). Each output pixel is the darkest
//! shade of its source block, so a block is lit iff any of its pixels is lit
//! and title strokes stay dark instead of washing out.
//! A status line with the cartridge title and the keys, and the key map
//! (arrows = Control Pad, X = A, Z = B, Enter = Start, Backspace = Select,
//! p pauses/resumes — the status line says `PAUSED` and the picture is
//! held; F5 saves the moment to `<ROM>.state` beside the ROM and F9 goes
//! back to it — the status line says `STATE SAVED` / `STATE LOADED` /
//! `NO STATE` for ~2 s, goal 3 M2; Esc or q quits). GOAL.md "How a person
//! uses it", as rewritten by TICKETS T2.
//!
//! T3: when the terminal answers a real-pixel protocol's documented probe
//! (graphics.rs: kitty APC G first, then sixel's DA1 level-4 answer, then
//! iTerm2 Feature Reporting's FILE), the picture goes out as real pixels;
//! every other terminal keeps the half-block path untouched.
//!
//! Drawing rule: a terminal cell covers two GB rows; its character lights the
//! halves that are not white — ▀ top, ▄ bottom, █ both, a space when both are
//! white — so the lit/unlit picture survives a colour-stripped capture (that
//! is exactly how `openloop look` decodes terminal captures); the fg/bg
//! truecolors carry the four greys for the eye. When scaled, each output
//! pixel is the darkest shade of its source block.

use std::fmt::Write as _;
use std::io::{self, Stdout, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::queue;
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};

use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};
use gb_core::mmu::{BTN_A, BTN_B, BTN_DOWN, BTN_LEFT, BTN_RIGHT, BTN_SELECT, BTN_START, BTN_UP};

pub use crate::graphics::SHADES;
use crate::{battery, graphics, statefile};

/// Integer-scale layout (T2 reopen): the largest picture that fits at a
/// whole-number scale — s ∈ {1,2,4,8}, each dividing 160 and 72 evenly, so
/// every output block is the same size. 1:1 at ≥160×73; the picture is
/// centred horizontally; the status line takes one row below it. A window
/// too small for even s=8 (under 20×10) keeps the clamped fractional fit, so
/// even a 1×2 terminal draws.
pub struct Layout {
    pub pic_cols: usize, // picture width in GB pixels (= terminal cells)
    pub pic_rows: usize, // picture height in terminal rows (2 GB rows each)
    pub off_x: usize,    // leading margin cells
}

/// The layout for a cols×rows terminal: the smallest s ∈ {1,2,4,8} whose
/// 160/s × 72/s picture fits (cols × rows-1), centred. None only when
/// nothing drawable remains (no column or no picture row + status row).
pub fn layout(cols: u16, rows: u16) -> Option<Layout> {
    if cols < 1 || rows < 2 {
        return None;
    }
    let (cols, avail) = (cols as u64, rows as u64 - 1);
    for s in [1u64, 2, 4, 8] {
        let (pc, pr) = (160 / s, 72 / s);
        if pc <= cols && pr <= avail {
            return Some(Layout {
                pic_cols: pc as usize,
                pic_rows: pr as usize,
                off_x: ((cols - pc) / 2) as usize,
            });
        }
    }
    // No even scale fits: clamp the fractional fit so the picture still draws.
    let (num, den) = if cols * 72 <= avail * 160 {
        (cols, 160u64)
    } else {
        (avail, 72u64)
    };
    let pic_cols = (160 * num / den).max(1) as usize;
    let pic_rows = (72 * num / den).max(1) as usize;
    Some(Layout {
        pic_cols,
        pic_rows,
        off_x: ((cols - pic_cols as u64) / 2) as usize,
    })
}

/// The 160×144 framebuffer resampled to pic_cols × 2·pic_rows: every output
/// pixel is the darkest (max shade index) of its source block — lit/unlit is
/// preserved (a block is lit iff any of its pixels is lit) and the shade
/// shown is the darkest present. At 1:1 the mapping is the identity.
fn scale(frame: &[u8], l: &Layout) -> Vec<u8> {
    let pw = l.pic_cols;
    let ph = 2 * l.pic_rows;
    let mut out = vec![0u8; pw * ph];
    for y in 0..ph {
        let y0 = y * 144 / ph;
        let y1 = (((y + 1) * 144).div_ceil(ph).max(y0 + 1)).min(144);
        for x in 0..pw {
            let x0 = x * 160 / pw;
            let x1 = (((x + 1) * 160).div_ceil(pw).max(x0 + 1)).min(160);
            let mut m = 0u8;
            for yy in y0..y1 {
                for xx in x0..x1 {
                    m = m.max(frame[yy * 160 + xx] & 3);
                }
            }
            out[y * pw + x] = m;
        }
    }
    out
}

const W: usize = 160;
const PICTURE_ROWS: usize = 72; // terminal rows of picture
/// A key press holds its button this long. Terminals without key-release
/// events report a held key by repeating it, which refreshes the hold; a
/// single tap therefore releases by itself instead of sticking.
const HOLD: Duration = Duration::from_millis(250);

/// Minimum frames a press is sampled for, however slow a redraw is. A
/// slow draw (a debug kitty frame at scale 8) can outlast `HOLD` before
/// the next frame is stepped, so a wall-clock-only release can drop a
/// tap after a single frame and the game never sees the press.
pub const MIN_HOLD_FRAMES: u32 = 5;

/// Whether a press held for `elapsed` (having been sampled for
/// `frames_since_press` frames) has outlived `HOLD`. The frame floor
/// keeps a tap visible for several frames even when redraws are slow.
pub fn hold_expired(elapsed: Duration, frames_since_press: u32, hold: Duration) -> bool {
    elapsed >= hold && frames_since_press >= MIN_HOLD_FRAMES
}

/// Pacing for the paused play loop: returns `(sleep, next)` for the
/// repaint just drawn. Ahead of schedule, sleep the remainder and
/// advance one frame; behind, resync `next` to now. Game time does not
/// advance while paused, so discarding the elapsed deadline is
/// correct — no catch-up debt accumulates to burst on resume.
pub fn schedule_next(next: Instant, now: Instant, frame_dur: Duration) -> (Duration, Instant) {
    let next = if next < now { now } else { next };
    let sleep = next.saturating_duration_since(now);
    (sleep, next + frame_dur)
}

/// Catch-up for the running play loop: how many Game Boy frames are due
/// at `now` given the next scheduled deadline `next`, and the first
/// deadline after `now`. Ahead of schedule nothing is due; at or past
/// the deadline, one frame is due per elapsed `frame_dur` interval
/// (the deadline itself plus every interval since), so a slow draw
/// steps `Gb` once per interval and draws only the latest frame —
/// drawn frames are dropped, never game time. The returned deadline is
/// always ahead of `now`, so the schedule never drifts behind.
pub fn catch_up_frames(next: Instant, now: Instant, frame_dur: Duration) -> (u32, Instant) {
    if now < next {
        return (0, next);
    }
    if frame_dur.is_zero() {
        return (1, next);
    }
    let steps = 1 + (now.duration_since(next).as_nanos() / frame_dur.as_nanos()) as u32;
    (steps, next + frame_dur * steps)
}

/// The 160×144 framebuffer (shade indices 0–3) as 72 rows × 160 characters:
/// ' ' when both GB rows are white (shade 0), '▀' top lit, '▄' bottom lit,
/// '█' both — lit = not white, the rule look decodes captures by.
pub fn half_block_chars(frame: &[u8]) -> Vec<char> {
    assert!(frame.len() == W * 144, "framebuffer must be 160×144");
    let mut out = Vec::with_capacity(W * PICTURE_ROWS);
    for y in 0..PICTURE_ROWS {
        for x in 0..W {
            let top = frame[2 * y * W + x] != 0;
            let bot = frame[(2 * y + 1) * W + x] != 0;
            out.push(match (top, bot) {
                (false, false) => ' ',
                (true, false) => '▀',
                (false, true) => '▄',
                (true, true) => '█',
            });
        }
    }
    out
}

/// One full frame of terminal output for a cols×rows window: cursor home, the
/// scaled picture rows with their truecolors, then the status line. No
/// clear-screen: callers redraw in place, every frame (a per-frame clear would
/// flicker). Every cell — lit or not — carries the colours its glyph must
/// paint, emitted whenever they differ from what we last emitted: the
/// terminal's SGR state persists across frames, so a cell that emits nothing
/// inherits the previous cell's colours (an unlit cell paints its bg — a white
/// cell inheriting a dark bg is T1's black bar). Every line is padded to
/// exactly `cols` visible cells with NBSPs: tmux's capture trims trailing
/// ASCII spaces, which would shrink the decoded frame below the window width
/// and drop an all-white last row; NBSPs are invisible and decode as unlit,
/// exactly like the spaces they replace. The padding counts visible cells, not
/// chars — escape sequences are not cells (counting them left rows short, so
/// their tails kept the previous frame's content: T1's smeared text).
pub fn screen_text_sized(frame: &[u8], title: &str, cols: u16, rows: u16) -> Option<String> {
    screen_text_sized_paused(frame, title, cols, rows, false)
}

/// As `screen_text_sized`, but the status line says `PAUSED` while
/// `paused` — the picture rows are identical either way (M6a).
pub fn screen_text_sized_paused(
    frame: &[u8],
    title: &str,
    cols: u16,
    rows: u16,
    paused: bool,
) -> Option<String> {
    screen_text_sized_with_notice(frame, title, cols, rows, paused, None)
}

/// As `screen_text_sized_paused`, but the status line also carries a
/// transient notice (`STATE SAVED` / `STATE LOADED` / `NO STATE`, goal 3
/// M2) — the picture rows are identical either way.
pub fn screen_text_sized_with_notice(
    frame: &[u8],
    title: &str,
    cols: u16,
    rows: u16,
    paused: bool,
    notice: Option<&str>,
) -> Option<String> {
    let l = layout(cols, rows)?;
    let scaled = scale(frame, &l);
    let pw = l.pic_cols;
    let mut lines: Vec<String> = Vec::with_capacity(l.pic_rows + 1);
    let mut fg: Option<(u8, u8, u8)> = None;
    let mut bg: Option<(u8, u8, u8)> = None;
    for y in 0..l.pic_rows {
        let mut row = String::with_capacity(cols as usize * 4);
        // The centring margin: unlit cells (a space paints only its bg).
        for _ in 0..l.off_x {
            let cf = fg.unwrap_or(SHADES[0]);
            push_cell(&mut row, &mut fg, &mut bg, ' ', cf, SHADES[0]);
        }
        for x in 0..pw {
            let top = scaled[2 * y * pw + x];
            let bot = scaled[(2 * y + 1) * pw + x];
            // fg = the colour the glyph paints, bg = the half the glyph
            // leaves to the background (a space paints only its bg).
            let c = match (top != 0, bot != 0) {
                (false, false) => ' ',
                (true, false) => '▀',
                (false, true) => '▄',
                (true, true) => '█',
            };
            let (cf, cb) = match c {
                ' ' => (fg.unwrap_or(SHADES[0]), SHADES[0]),
                '▀' => (SHADES[(top & 3) as usize], SHADES[(bot & 3) as usize]),
                '▄' => (SHADES[(bot & 3) as usize], SHADES[(top & 3) as usize]),
                _ => (SHADES[(top & 3) as usize], SHADES[(bot & 3) as usize]),
            };
            push_cell(&mut row, &mut fg, &mut bg, c, cf, cb);
        }
        pad_row(&mut row);
        // Right margin cells carry their own white background. A bare NBSP
        // inherits the last picture cell, so a row that ends on black paints
        // the margin black while the left margin stays white.
        for _ in (l.off_x + pw)..cols as usize {
            let cf = fg.unwrap_or(SHADES[0]);
            push_cell(&mut row, &mut fg, &mut bg, '\u{a0}', cf, SHADES[0]);
        }
        lines.push(row);
    }
    let mut s = String::with_capacity(cols as usize * (rows as usize + 1) * 6);
    s.push_str("\x1b[H");
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            s.push_str("\r\n");
        }
        s.push_str(line);
    }
    s.push_str("\r\n");
    // Status colours go out immediately before the status text. The picture
    // changes SGR as it draws, so a reset written before the picture is gone
    // by the time the status is printed and the status inherits the last
    // picture cell — black on black on a title row.
    let _ = write!(s, "\x1b[38;2;0;0;0m\x1b[48;2;255;255;255m");
    // The status holds exactly `cols` visible cells: truncated to the window
    // width (it never wraps), no escapes in it, so chars() counts cells.
    s.push_str(&status_text(title, cols, paused, notice));
    // A wide, short window can leave rows under the status. Paint them white
    // so the terminal's own background does not show through as a black band.
    let painted = l.pic_rows + 1;
    if painted < rows as usize {
        let _ = write!(s, "\x1b[48;2;255;255;255m");
        for _ in painted..rows as usize {
            s.push_str("\r\n");
            for _ in 0..cols {
                s.push('\u{a0}');
            }
        }
    }
    Some(s)
}

/// The status line (cartridge title + keys), exactly `cols` visible cells:
/// truncated to the window width (it never wraps), no escapes in it, so
/// chars() counts cells; trailing ASCII spaces become NBSPs (pad_row).
/// Single spaces keep the longest title (15 chars) plus `PAUSED` inside
/// 100 columns; if a narrower window cannot hold both, `PAUSED` leads the
/// line so the pause state is never clipped. A transient notice (goal 3
/// M2: `STATE SAVED` / `STATE LOADED` / `NO STATE`) takes `PAUSED`'s slot
/// and the same lead-when-too-wide fallback.
fn status_text(title: &str, cols: u16, paused: bool, notice: Option<&str>) -> String {
    let base = format!(
        "{title} arrows: d-pad X: A Z: B Enter: Start Backspace: Select Esc/q: quit p: pause F5: save F9: load"
    );
    let extra = notice.or(paused.then_some("PAUSED"));
    let fits = extra.is_none_or(|e| base.chars().count() + 1 + e.len() <= cols as usize);
    let mut status: String = match extra {
        Some(e) if fits => format!("{base} {e}"),
        Some(e) => format!("{e} {base}"),
        None => base.clone(),
    };
    status = status.chars().take(cols as usize).collect();
    pad_row(&mut status);
    for _ in status.chars().count()..cols as usize {
        status.push('\u{a0}');
    }
    status
}

/// The 1:1 frame (GOAL.md's 160×73 layout — what ≥160×73 terminals get).
pub fn screen_text(frame: &[u8], title: &str) -> String {
    screen_text_paused(frame, title, false)
}

/// As `screen_text`, with the status line saying `PAUSED` while paused.
pub fn screen_text_paused(frame: &[u8], title: &str, paused: bool) -> String {
    screen_text_with_notice(frame, title, if paused { Some("PAUSED") } else { None })
}

/// As `screen_text`, with a transient notice in the status line (goal 3
/// M2). `PAUSED` arrives through the same slot, so this covers both.
pub fn screen_text_with_notice(frame: &[u8], title: &str, notice: Option<&str>) -> String {
    screen_text_sized_with_notice(
        frame,
        title,
        W as u16,
        (PICTURE_ROWS + 1) as u16,
        false,
        notice,
    )
    .expect("160x73 always has a layout")
}

/// One cell with its fg/bg SGR, emitted on change (see screen_text_sized).
fn push_cell(
    row: &mut String,
    fg: &mut Option<(u8, u8, u8)>,
    bg: &mut Option<(u8, u8, u8)>,
    c: char,
    cf: (u8, u8, u8),
    cb: (u8, u8, u8),
) {
    if *fg != Some(cf) {
        let _ = write!(row, "\x1b[38;2;{};{};{}m", cf.0, cf.1, cf.2);
        *fg = Some(cf);
    }
    if *bg != Some(cb) {
        let _ = write!(row, "\x1b[48;2;{};{};{}m", cb.0, cb.1, cb.2);
        *bg = Some(cb);
    }
    row.push(c);
}

/// Trailing ASCII spaces become NBSPs (tmux's capture trims spaces; NBSPs are
/// invisible and decode as unlit, exactly like the spaces they replace), so
/// the row holds exactly 160 visible cells. The row's last ' ' cell emitted
/// bg=white, so the NBSPs inherit white.
fn pad_row(row: &mut String) {
    let keep = row.trim_end_matches(' ').len();
    let pad = row.len() - keep;
    row.truncate(keep);
    for _ in 0..pad {
        row.push('\u{a0}');
    }
}

/// What one terminal run plays: the cartridge, the loaded battery save,
/// the optional starting state payload and the file F5/F9 use (goal 3
/// M2). Grouped so the play loops stay under clippy's argument limit.
pub struct Run<'a> {
    pub cart: &'a Cartridge,
    pub save: Option<battery::LoadedSave>,
    pub state: Option<Vec<u8>>,
    pub state_file: Option<PathBuf>,
}

/// Run the game in the terminal until Esc or q. The terminal is left as it
/// was — alternate screen left, raw mode off — even on panic or error.
/// cols×rows is the terminal window the picture scales to (T2); main.rs has
/// already refused sizes with no drawable layout.
pub fn run(cols: u16, rows: u16, run: Run<'_>) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut out = io::stdout();
    queue!(out, EnterAlternateScreen, Clear(ClearType::All), Hide)?;
    out.flush()?;
    let _restore = Restore;
    // T3's goal change: when the terminal answers a real-pixel protocol's
    // documented probe (kitty APC G, else sixel DA1, else iTerm2 Feature
    // Reporting — graphics.rs), the picture goes out as real pixels; every
    // other terminal keeps the half-block path below, untouched.
    match graphics::detect() {
        Some(graphics::Backend::Kitty(w, h)) => play_kitty(&run, &mut out, (w, h), cols, rows),
        Some(graphics::Backend::Sixel) => play_sixel(&run, &mut out, cols, rows),
        Some(graphics::Backend::ITerm) => play_iterm(&run, &mut out),
        None => play(&run, &mut out, cols, rows),
    }
}

/// Puts the terminal back on Drop, so a panic cannot leave it raw.
struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = crossterm::execute!(io::stdout(), LeaveAlternateScreen, Show);
        let _ = terminal::disable_raw_mode();
    }
}

/// The play loop: input, one Game Boy frame, one redraw, paced at the
/// console's own 59.73 frames/s (CYCLES_PER_FRAME / 4.194304 MHz). `draw`
/// paints the framebuffer; Ok(false) stops the loop.
/// The play loop wrapper: installs the loaded battery save (M5),
/// runs the loop, then writes the raw cartridge RAM back to the
/// `.sav` on quit — on every exit path, including a draw error.
fn play_loop(
    run: &Run<'_>,
    draw: impl FnMut(&[u8], bool, Option<&str>) -> io::Result<bool>,
) -> io::Result<()> {
    let mut gb = Gb::new(run.cart);
    if let Some(initial) = run.save.as_ref().and_then(|s| s.initial.as_ref()) {
        let _ = gb.load_cart_ram(initial); // size already checked by battery::load
    }
    // Goal 3: `--load-state FILE` starts the game at that moment in the
    // terminal too (GOAL "How a person uses it"); the state carries the
    // cartridge RAM of that moment, so the `.sav` written on quit is the
    // restored one.
    if let Some(payload) = &run.state {
        gb.load_state(payload)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    }
    let result = play_loop_inner(&mut gb, draw, run.state_file.as_deref());
    if let Some(s) = &run.save {
        let _ = battery::save(&s.path, gb.cart_ram());
    }
    result
}

/// How long the status line shows a `STATE SAVED` / `STATE LOADED` /
/// `NO STATE` notice (GOAL: "for about two seconds").
const NOTICE: Duration = Duration::from_secs(2);

fn play_loop_inner(
    gb: &mut Gb,
    mut draw: impl FnMut(&[u8], bool, Option<&str>) -> io::Result<bool>,
    state_file: Option<&Path>,
) -> io::Result<()> {
    let frame_dur = Duration::from_secs_f64(CYCLES_PER_FRAME as f64 / 4_194_304.0);
    // Due immediately, so the first frame steps at once; catch_up_frames
    // then schedules each subsequent deadline one interval on.
    let mut next = Instant::now();
    let mut buttons: u8 = 0;
    let mut held = [None::<Instant>; 8];
    // Frames each held button has been sampled for since its press; a
    // slow redraw can outlast HOLD before the next frame is stepped, so
    // expiry also waits for MIN_HOLD_FRAMES samples (hold_expired).
    let mut seen = [0u32; 8];
    let mut paused = false;
    // The live save-state notice (goal 3 M2; M3 made it a dynamic String
    // so a refused state can say what is wrong) and when it was raised.
    let mut notice: Option<(String, Instant)> = None;
    loop {
        while event::poll(Duration::ZERO)? {
            if let Event::Key(k) = event::read()? {
                match k.code {
                    KeyCode::Char('q') | KeyCode::Esc if k.kind == KeyEventKind::Press => {
                        return Ok(());
                    }
                    KeyCode::Char('p') | KeyCode::Char('P') if k.kind == KeyEventKind::Press => {
                        paused = !paused;
                        // A button held at pause must not stick into the
                        // resumed game.
                        buttons = 0;
                        held = [None; 8];
                        seen = [0; 8];
                    }
                    // Goal 3 M2: F5 saves this moment to `<ROM>.state`
                    // beside the ROM, F9 goes back to it (GOAL "How a
                    // person uses it"). M3: a refused or unreadable state
                    // says what is wrong (`STATE REFUSED: …`) and the
                    // game simply goes on — `load_state` restored the
                    // machine, so nothing is half-loaded (GOAL outcome 3).
                    KeyCode::F(5) if k.kind == KeyEventKind::Press => {
                        if let Some(path) = state_file {
                            if statefile::write(path, &gb.save_state()).is_ok() {
                                notice = Some(("STATE SAVED".into(), Instant::now()));
                            }
                        }
                    }
                    KeyCode::F(9) if k.kind == KeyEventKind::Press => {
                        if let Some(path) = state_file {
                            if !path.exists() {
                                notice = Some(("NO STATE".into(), Instant::now()));
                            } else {
                                let outcome = statefile::read(path)
                                    .and_then(|p| gb.load_state(&p).map_err(|e| e.to_string()));
                                match outcome {
                                    Ok(()) => {
                                        notice = Some(("STATE LOADED".into(), Instant::now()))
                                    }
                                    Err(e) => {
                                        notice =
                                            Some((format!("STATE REFUSED: {e}"), Instant::now()))
                                    }
                                }
                            }
                        }
                    }
                    _ if paused => {}
                    KeyCode::Char('x') | KeyCode::Char('X') => {
                        set(&mut buttons, &mut held, &mut seen, BTN_A, k.kind);
                    }
                    KeyCode::Char('z') | KeyCode::Char('Z') => {
                        set(&mut buttons, &mut held, &mut seen, BTN_B, k.kind);
                    }
                    KeyCode::Enter => set(&mut buttons, &mut held, &mut seen, BTN_START, k.kind),
                    KeyCode::Backspace => {
                        set(&mut buttons, &mut held, &mut seen, BTN_SELECT, k.kind);
                    }
                    KeyCode::Up => set(&mut buttons, &mut held, &mut seen, BTN_UP, k.kind),
                    KeyCode::Down => set(&mut buttons, &mut held, &mut seen, BTN_DOWN, k.kind),
                    KeyCode::Left => set(&mut buttons, &mut held, &mut seen, BTN_LEFT, k.kind),
                    KeyCode::Right => set(&mut buttons, &mut held, &mut seen, BTN_RIGHT, k.kind),
                    _ => {}
                }
            }
        }
        if paused {
            // Hold the last frame: no CPU/PPU step, so the picture on
            // screen is exactly the one from before `p`; the draw below
            // repaints it with the PAUSED status line.
            if !draw(gb.frame_buffer(), true, notice_text(&notice))? {
                return Ok(());
            }
            let (sleep, new_next) = schedule_next(next, Instant::now(), frame_dur);
            next = new_next;
            std::thread::sleep(sleep);
            continue;
        }
        // How many frame intervals have elapsed since the last
        // deadline? A slow draw owes several steps, all taken before
        // the single draw below — drawn frames are dropped, never
        // game time (GOAL.md M6: one minute of play is one minute of
        // game time, also when the terminal is slow to draw).
        let (steps, new_next) = catch_up_frames(next, Instant::now(), frame_dur);
        if steps == 0 {
            std::thread::sleep(new_next.saturating_duration_since(Instant::now()));
            continue;
        }
        next = new_next;
        // release holds that timed out (no release event will come);
        // `seen` counts game frames sampled, so a catch-up burst
        // samples the press once per step it actually took.
        let now = Instant::now();
        for (i, t) in held.iter().enumerate() {
            if buttons & (1 << i) != 0 {
                seen[i] += steps;
                if t.is_some_and(|t| hold_expired(now.duration_since(t), seen[i], HOLD)) {
                    buttons &= !(1 << i);
                }
            }
        }
        gb.mmu_mut().set_buttons(buttons);
        for _ in 0..steps {
            gb.step(CYCLES_PER_FRAME);
        }
        if !draw(gb.frame_buffer(), false, notice_text(&notice))? {
            return Ok(());
        }
        // Sleep only the remainder to the next deadline, if the draw
        // left any; if it overshot, the next iteration's
        // catch_up_frames steps the missed intervals instead.
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
}

/// The half-block play loop: one full screen_text_sized frame per game frame.
/// The window size is read again every frame. Terminals often report 80×24
/// until the window is mapped, and a later resize never reached a size that
/// was captured only at startup — the picture then stayed inside that first
/// rectangle while the rest of the window stayed black.
fn play(run: &Run<'_>, out: &mut Stdout, cols: u16, rows: u16) -> io::Result<()> {
    let title = run.cart.title().to_string();
    let mut cols = cols;
    let mut rows = rows;
    play_loop(run, |frame, paused, notice| {
        if let Ok((c, r)) = terminal::size() {
            if c >= 1 && r >= 2 && (c, r) != (cols, rows) {
                cols = c;
                rows = r;
                queue!(out, Clear(ClearType::All))?;
            }
        }
        match screen_text_sized_with_notice(frame, &title, cols, rows, paused, notice) {
            Some(text) => {
                out.write_all(text.as_bytes())?;
                out.flush()?;
                Ok(true)
            }
            // main.rs refuses sizes without a layout before the loop starts.
            None => Ok(false),
        }
    })
}

/// The graphics play loop (T3): the framebuffer as real pixels via the kitty
/// graphics protocol at the whole-number scale from the window's pixel size.
/// Every frame deletes the previous image exactly once before its put (T4's
/// strobe: a put without its delete accumulates images — the whole picture
/// blinks) — and the ids alternate (T6): the delete removes the image buried
/// under the displayed one, so the picture is never blanked while its
/// replacement uploads (a real kitty window stayed black on a delete of the
/// displayed id: the upload outlasts the frame). The status line follows the
/// picture when it fits under it (cell height from CSI 16t, one row);
/// otherwise the picture stands alone.
fn play_kitty(
    run: &Run<'_>,
    out: &mut Stdout,
    win: (u32, u32),
    cols: u16,
    rows: u16,
) -> io::Result<()> {
    let scale = ((win.0 / 160).min(win.1 / 144)).max(1) as usize;
    let title = run.cart.title().to_string();
    let status_fits = graphics::cell_height()
        .is_some_and(|ch| (144 * scale).div_ceil(ch as usize) < rows as usize);
    let mut img = 0usize;
    play_loop(run, |frame, paused, notice| {
        let id = graphics::IMG_IDS[img];
        out.write_all(&graphics::apc_delete(id))?;
        out.write_all(b"\x1b[H")?;
        out.write_all(&graphics::apc_frame(frame, scale, id))?;
        if status_fits {
            out.write_all(status_text(&title, cols, paused, notice).as_bytes())?;
        }
        out.flush()?;
        img = (img + 1) % graphics::IMG_IDS.len();
        Ok(true)
    })
}

/// The sixel play loop (T3): the framebuffer as a DCS sixel image per frame
/// (graphics.rs), at native 160×144 — the picture stands alone, no status
/// line (the image owns the grid).
fn play_sixel(run: &Run<'_>, out: &mut Stdout, cols: u16, rows: u16) -> io::Result<()> {
    let scale = graphics::window_pixels()
        .map(|(w, h)| ((w / 160).min(h / 144)).max(1) as usize)
        .unwrap_or(1);
    let title = run.cart.title().to_string();
    let _ = rows;
    play_loop(run, |frame, paused, notice| {
        out.write_all(b"\x1b[H")?;
        out.write_all(&graphics::sixel_frame(frame, scale))?;
        out.write_all(b"\r\n")?;
        out.write_all(status_text(&title, cols, paused, notice).as_bytes())?;
        out.flush()?;
        Ok(true)
    })
}

/// The iTerm2 play loop (T3): the framebuffer as an OSC 1337;File= inline
/// image per frame (graphics.rs), at native 160×144.
fn play_iterm(run: &Run<'_>, out: &mut Stdout) -> io::Result<()> {
    play_loop(run, |frame, _paused, _notice| {
        out.write_all(b"\x1b[H")?;
        out.write_all(&graphics::iterm_frame(frame))?;
        out.flush()?;
        Ok(true)
    })
}

/// The notice still on screen (raised less than `NOTICE` ago), if any.
fn notice_text(notice: &Option<(String, Instant)>) -> Option<&str> {
    notice
        .as_ref()
        .filter(|(_, raised)| raised.elapsed() < NOTICE)
        .map(|(text, _)| text.as_str())
}

/// Press or release one button (bit = BTN_*), remembering when it was held.
fn set(
    buttons: &mut u8,
    held: &mut [Option<Instant>; 8],
    seen: &mut [u32; 8],
    bit: u8,
    kind: KeyEventKind,
) {
    let i = bit.trailing_zeros() as usize;
    if kind == KeyEventKind::Release {
        *buttons &= !bit;
        held[i] = None;
        seen[i] = 0;
    } else {
        *buttons |= bit;
        held[i] = Some(Instant::now());
        seen[i] = 0;
    }
}
