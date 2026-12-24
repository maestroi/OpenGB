//! Pause (M6a): the status line lists every key, including `p`, and says
//! `PAUSED` while paused. Ground truth is GOAL.md: "`p` pauses and resumes
//! the game; while paused the status line says `PAUSED` and the picture
//! stays on screen. The status line under the screen lists every key
//! (including `p`)."

use opengb::term;

fn status_line(text: &str) -> String {
    // Picture is 72 rows at 160x73; status is the last line. Strip SGR so
    // the assertion is about visible text only.
    let last = text.lines().last().unwrap();
    let mut out = String::new();
    let mut chars = last.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c2 in chars.by_ref() {
                if c2 == 'm' {
                    break;
                }
            }
        } else if c != '\u{a0}' {
            out.push(c);
        }
    }
    out
}

#[test]
fn status_line_lists_p_pause() {
    let frame = vec![0u8; 160 * 144];
    let status = status_line(&term::screen_text(&frame, "LIBBET"));
    assert!(
        status.to_lowercase().contains("p"),
        "status line must list the pause key: {status:?}"
    );
    assert!(
        status.to_lowercase().contains("pause"),
        "status line must say 'pause': {status:?}"
    );
    assert!(
        !status.contains("PAUSED"),
        "unpaused status must not claim PAUSED: {status:?}"
    );
}

#[test]
fn paused_status_says_paused_and_keeps_picture() {
    let mut frame = vec![0u8; 160 * 144];
    frame[0] = 1;
    frame[160] = 2;
    frame[1000] = 3;
    let running = term::screen_text_paused(&frame, "LIBBET", false);
    let paused = term::screen_text_paused(&frame, "LIBBET", true);
    assert!(
        status_line(&paused).contains("PAUSED"),
        "paused status must say PAUSED: {:?}",
        status_line(&paused)
    );
    // The picture rows (everything before the status line) are identical:
    // pausing changes only the status line, never the picture.
    let pic = |t: &str| t.lines().take(72).collect::<Vec<_>>().join("\n");
    assert_eq!(pic(&running), pic(&paused));
    assert_ne!(
        status_line(&running),
        status_line(&paused),
        "paused and running status lines must differ"
    );
}

fn visible_text(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c2 in chars.by_ref() {
                if c2 == 'm' {
                    break;
                }
            }
        } else if c != '\u{a0}' {
            out.push(c);
        }
    }
    out
}

#[test]
fn paused_status_sized_100x40_long_title() {
    // Renegade Rush's 12-char title pushed the old double-spaced line to
    // 103 cells, so `PAUSED` clipped to "PAU" at 100 columns (GOAL M6).
    // The full pause state and every key must survive at 100x40.
    let frame = vec![0u8; 160 * 144];
    let text =
        term::screen_text_sized_paused(&frame, "RENEGADERUSH", 100, 40, true).expect("layout");
    let lines: Vec<String> = text.lines().map(visible_text).collect();
    let status = lines
        .iter()
        .find(|l| l.contains("PAUSED") || l.contains("arrows: d-pad"))
        .expect("status line present");
    assert!(
        status.contains("PAUSED"),
        "paused status must show full PAUSED: {status:?}"
    );
    for key in [
        "arrows: d-pad",
        "X: A",
        "Z: B",
        "Enter: Start",
        "Backspace: Select",
        "quit",
        "p: pause",
    ] {
        assert!(
            status.contains(key),
            "paused status must still list {key:?}: {status:?}"
        );
    }
}

#[test]
fn paused_status_sized_160x80() {
    // The M6a check captures at 160x80 and reads line 73 (72 picture rows
    // + status).
    let frame = vec![0u8; 160 * 144];
    let text = term::screen_text_sized_paused(&frame, "LIBBET", 160, 80, true).expect("layout");
    let line73 = text.lines().nth(72).expect("line 73");
    assert!(line73.contains("PAUSED"), "line 73 must say PAUSED");
    assert!(line73.to_lowercase().contains("pause"));
}
