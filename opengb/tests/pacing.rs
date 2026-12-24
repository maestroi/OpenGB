//! Pacing: the play loop must run at the console's own speed without
//! drifting — one minute of play is one minute of game time. Ahead of
//! schedule it sleeps the remainder; behind (a slow draw) it steps `Gb`
//! once per elapsed frame interval and draws only the latest frame, so
//! drawn frames are dropped but game time never is.
//! A key press must also be sampled for several frames however slow a
//! redraw is, or a tap is dropped before the game sees it.

use std::time::{Duration, Instant};

use opengb::term::{catch_up_frames, hold_expired, schedule_next, MIN_HOLD_FRAMES};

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
fn catch_up_ahead_of_schedule_steps_nothing() {
    let now = Instant::now();
    let (steps, next) = catch_up_frames(now + Duration::from_millis(6), now, FRAME);
    assert_eq!(steps, 0);
    assert_eq!(next, now + Duration::from_millis(6));
}

#[test]
fn catch_up_on_schedule_steps_exactly_one() {
    let now = Instant::now();
    let (steps, next) = catch_up_frames(now, now, FRAME);
    assert_eq!(steps, 1);
    assert_eq!(next, now + FRAME);
}

#[test]
fn catch_up_two_intervals_late_steps_three() {
    let now = Instant::now();
    // The deadline, one interval and two intervals ago are all due:
    // stepping once would drop two frames of game time.
    let (steps, next) = catch_up_frames(now - Duration::from_millis(32), now, FRAME);
    assert_eq!(steps, 3);
    assert_eq!(next, now + FRAME);
}

#[test]
fn catch_up_after_a_slow_draw_steps_per_elapsed_interval() {
    let now = Instant::now();
    // A ~50 ms draw at a 16 ms frame: four intervals have elapsed, so
    // four steps keep game time with wall clock and the next deadline
    // lands 14 ms ahead (four intervals from 50 ms ago).
    let (steps, next) = catch_up_frames(now - Duration::from_millis(50), now, FRAME);
    assert_eq!(steps, 4);
    assert_eq!(next, now + Duration::from_millis(14));
}

#[test]
fn catch_up_after_a_long_stall_keeps_all_game_time() {
    let now = Instant::now();
    // 160 ms = ten intervals late: eleven deadlines are due, not one.
    let (steps, next) = catch_up_frames(now - Duration::from_millis(160), now, FRAME);
    assert_eq!(steps, 11);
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
