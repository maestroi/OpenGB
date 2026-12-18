//! term.rs — the terminal frontend (M4): raw mode, the 160×144 picture drawn
//! with half-block characters (two Game Boy rows per terminal row), a status
//! line with the cartridge title and the keys, and the key map (arrows =
//! Control Pad, X = A, Z = B, Enter = Start, Backspace = Select; Esc or q
//! quits). GOAL.md "How a person uses it".
//!
//! Drawing rule: a terminal cell covers two GB rows; its character lights the
//! halves that are not white — ▀ top, ▄ bottom, █ both, a space when both are
//! white — so the lit/unlit picture survives a colour-stripped capture (that
//! is exactly how `openloop look` decodes terminal captures); the fg/bg
//! truecolors carry the four greys for the eye.

use std::fmt::Write as _;
use std::io::{self, Stdout, Write};
use std::time::{Duration, Instant};

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::queue;
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};

use gb_core::cartridge::Cartridge;
use gb_core::gb::{Gb, CYCLES_PER_FRAME};
use gb_core::mmu::{BTN_A, BTN_B, BTN_DOWN, BTN_LEFT, BTN_RIGHT, BTN_SELECT, BTN_START, BTN_UP};

/// GOAL.md: the screen needs a terminal of at least 160 columns by 73 rows
/// (72 picture rows + 1 status row); smaller gets a one-line message.
pub const MIN_COLS: u16 = 160;
pub const MIN_ROWS: u16 = 73;

/// GOAL.md grey shades for colors 0–3 (lightest to darkest), as RGB.
pub const SHADES: [(u8, u8, u8); 4] = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)];

const W: usize = 160;
const PICTURE_ROWS: usize = 72; // terminal rows of picture
/// A key press holds its button this long. Terminals without key-release
/// events report a held key by repeating it, which refreshes the hold; a
/// single tap therefore releases by itself instead of sticking.
const HOLD: Duration = Duration::from_millis(250);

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

/// One full frame of terminal output: cursor home, the 72 picture rows with
/// their truecolors, then the status line. No clear-screen: callers redraw in
/// place, every frame (a per-frame clear would flicker). Every cell — lit or
/// not — carries the colours its glyph must paint, emitted whenever they
/// differ from what we last emitted: the terminal's SGR state persists across
/// frames, so a cell that emits nothing inherits the previous cell's colours
/// (an unlit cell paints its bg — a white cell inheriting a dark bg is T1's
/// black bar). Every line is padded to exactly 160 cells with NBSPs: tmux's
/// capture trims trailing ASCII spaces, which would shrink the decoded frame
/// below 160 columns and drop an all-white last row; NBSPs are invisible and
/// decode as unlit, exactly like the spaces they replace. The padding counts
/// visible cells, not chars — escape sequences are not cells (counting them
/// left rows short of 160 cells, so their tails kept the previous frame's
/// content: T1's smeared text).
pub fn screen_text(frame: &[u8], title: &str) -> String {
    let chars = half_block_chars(frame);
    let mut lines: Vec<String> = Vec::with_capacity(PICTURE_ROWS + 1);
    let mut fg: Option<(u8, u8, u8)> = None;
    let mut bg: Option<(u8, u8, u8)> = None;
    for y in 0..PICTURE_ROWS {
        let mut row = String::with_capacity(W * 4);
        for x in 0..W {
            let top = frame[2 * y * W + x];
            let bot = frame[(2 * y + 1) * W + x];
            let c = chars[y * W + x];
            // fg = the colour the glyph paints, bg = the half the glyph
            // leaves to the background (a space paints only its bg).
            let (cf, cb) = match c {
                ' ' => (fg.unwrap_or(SHADES[0]), SHADES[0]),
                '▀' => (SHADES[(top & 3) as usize], SHADES[(bot & 3) as usize]),
                '▄' => (SHADES[(bot & 3) as usize], SHADES[(top & 3) as usize]),
                _ => (SHADES[(top & 3) as usize], SHADES[(bot & 3) as usize]),
            };
            if fg != Some(cf) {
                let _ = write!(row, "\x1b[38;2;{};{};{}m", cf.0, cf.1, cf.2);
                fg = Some(cf);
            }
            if bg != Some(cb) {
                let _ = write!(row, "\x1b[48;2;{};{};{}m", cb.0, cb.1, cb.2);
                bg = Some(cb);
            }
            row.push(c);
        }
        pad_row(&mut row);
        lines.push(row);
    }
    let mut s = String::with_capacity(W * (PICTURE_ROWS + 2) * 6);
    s.push_str("\x1b[H");
    // The status line on an explicit readable black-on-white — never the
    // picture's last colours (T1's garbled status).
    if fg != Some(SHADES[3]) || bg != Some(SHADES[0]) {
        let _ = write!(s, "\x1b[38;2;0;0;0m\x1b[48;2;255;255;255m");
    }
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            s.push_str("\r\n");
        }
        s.push_str(line);
    }
    s.push_str("\r\n");
    let mut status =
        format!("{title}  arrows: d-pad  X: A  Z: B  Enter: Start  Backspace: Select  Esc/q: quit");
    pad_row(&mut status);
    // The status line holds exactly 160 visible cells too (no escapes in it,
    // so chars() counts cells): a capture row never shrinks below the frame.
    for _ in status.chars().count()..W {
        status.push('\u{a0}');
    }
    s.push_str(&status);
    s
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

/// Run the game in the terminal until Esc or q. The terminal is left as it
/// was — alternate screen left, raw mode off — even on panic or error.
pub fn run(cart: &Cartridge) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut out = io::stdout();
    queue!(out, EnterAlternateScreen, Clear(ClearType::All), Hide)?;
    out.flush()?;
    let _restore = Restore;
    play(cart, &mut out)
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
/// console's own 59.73 frames/s (CYCLES_PER_FRAME / 4.194304 MHz).
fn play(cart: &Cartridge, out: &mut Stdout) -> io::Result<()> {
    let mut gb = Gb::new(cart);
    let title = cart.title().to_string();
    let frame_dur = Duration::from_secs_f64(CYCLES_PER_FRAME as f64 / 4_194_304.0);
    let mut next = Instant::now() + frame_dur;
    let mut buttons: u8 = 0;
    let mut held = [None::<Instant>; 8];
    loop {
        while event::poll(Duration::ZERO)? {
            if let Event::Key(k) = event::read()? {
                match k.code {
                    KeyCode::Char('q') | KeyCode::Esc if k.kind == KeyEventKind::Press => {
                        return Ok(());
                    }
                    KeyCode::Char('x') | KeyCode::Char('X') => {
                        set(&mut buttons, &mut held, BTN_A, k.kind);
                    }
                    KeyCode::Char('z') | KeyCode::Char('Z') => {
                        set(&mut buttons, &mut held, BTN_B, k.kind);
                    }
                    KeyCode::Enter => set(&mut buttons, &mut held, BTN_START, k.kind),
                    KeyCode::Backspace => set(&mut buttons, &mut held, BTN_SELECT, k.kind),
                    KeyCode::Up => set(&mut buttons, &mut held, BTN_UP, k.kind),
                    KeyCode::Down => set(&mut buttons, &mut held, BTN_DOWN, k.kind),
                    KeyCode::Left => set(&mut buttons, &mut held, BTN_LEFT, k.kind),
                    KeyCode::Right => set(&mut buttons, &mut held, BTN_RIGHT, k.kind),
                    _ => {}
                }
            }
        }
        // release holds that timed out (no release event will come)
        let now = Instant::now();
        for (i, t) in held.iter_mut().enumerate() {
            if buttons & (1 << i) != 0 && !t.is_some_and(|t| now.duration_since(t) < HOLD) {
                buttons &= !(1 << i);
            }
        }
        gb.mmu_mut().set_buttons(buttons);
        gb.step(CYCLES_PER_FRAME);
        out.write_all(screen_text(gb.frame_buffer(), &title).as_bytes())?;
        out.flush()?;
        let now = Instant::now();
        if next < now {
            next = now; // behind real time: resync instead of drifting
        }
        let sleep = next.saturating_duration_since(now);
        next += frame_dur;
        std::thread::sleep(sleep);
    }
}

/// Press or release one button (bit = BTN_*), remembering when it was held.
fn set(buttons: &mut u8, held: &mut [Option<Instant>; 8], bit: u8, kind: KeyEventKind) {
    let i = bit.trailing_zeros() as usize;
    if kind == KeyEventKind::Release {
        *buttons &= !bit;
        held[i] = None;
    } else {
        *buttons |= bit;
        held[i] = Some(Instant::now());
    }
}
