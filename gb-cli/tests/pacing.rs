//! Pacing: the play loop must run at the console's own speed without
//! drifting — ahead of schedule it sleeps the remainder, behind (a slow
//! draw) it resyncs and drops drawn frames instead of slowing the game.
//! A key press must also be sampled for several frames however slow a
//! redraw is, or a tap is dropped before the game sees it.

use std::time::{Duration, Instant};

use gb_cli::term::{hold_expired, schedule_next, MIN_HOLD_FRAMES};

const FRAME: Duration = Duration::from_millis(16);
const HOLD: Duration = Duration::from_millis(250);

#[test]
fn ahead_of_schedule_sleeps_the_remainder() {
    let now = Instant::now();
    let (sleep, next) = schedule_next(now + Duration::from_millis(6), now, FRAME);
    assert_eq!(sleep, Duration::from_millis(6));
    assert_eq!(next, now + Duration::from_millis(22));
}

#[test]
fn behind_schedule_resyncs_instead_of_accumulating_debt() {
    let now = Instant::now();
    // Two frames late: no negative sleep, no catch-up burst — the next
    // deadline is one frame from now, so a slow draw drops frames
    // instead of slowing the game down to catch up.
    let (sleep, next) = schedule_next(now - Duration::from_millis(32), now, FRAME);
    assert_eq!(sleep, Duration::ZERO);
    assert_eq!(next, now + FRAME);
}

#[test]
fn on_schedule_advances_exactly_one_frame() {
    let now = Instant::now();
    let (sleep, next) = schedule_next(now, now, FRAME);
    assert_eq!(sleep, Duration::ZERO);
    assert_eq!(next, now + FRAME);
}

#[test]
fn a_tap_is_sampled_for_several_frames_even_when_draws_are_slow() {
    // 300 ms elapsed but only one frame sampled (each draw took >250 ms):
    // the press must not expire yet.
    assert!(!hold_expired(Duration::from_millis(300), 1, HOLD));
    assert!(!hold_expired(
        Duration::from_millis(300),
        MIN_HOLD_FRAMES - 1,
        HOLD
    ));
}

#[test]
fn a_press_expires_once_held_long_enough_and_sampled_enough() {
    assert!(hold_expired(
        Duration::from_millis(300),
        MIN_HOLD_FRAMES,
        HOLD
    ));
    // Long held but barely sampled still is not "long enough" in frames.
    assert!(!hold_expired(Duration::from_millis(10_000), 1, HOLD));
}

#[test]
fn a_press_does_not_expire_before_the_hold() {
    assert!(!hold_expired(Duration::from_millis(249), 100, HOLD));
    assert!(hold_expired(HOLD, 100, HOLD));
}
