//! Integer-scale layout (ARCHITECTURE.md `term.rs`, GOAL.md "whole-number
//! scale that fits the window"): the largest picture at a whole-number scale
//! s in {1, 2, 4, 8} (each dividing 160 and 72 evenly) that fits
//! cols x (rows-1), centred. Windows too small for even s=8 keep the clamped
//! fractional fit. Red on the fractional layout that replaced this rule:
//! 100x40 came out 86x39 instead of the s=2 picture 80x36.

use opengb::term::layout;

fn expect(cols: u16, rows: u16, pic_cols: usize, pic_rows: usize, off_x: usize) {
    let l = layout(cols, rows).unwrap_or_else(|| panic!("{cols}x{rows}: no layout"));
    assert_eq!(
        (l.pic_cols, l.pic_rows, l.off_x),
        (pic_cols, pic_rows, off_x),
        "{cols}x{rows}"
    );
}

#[test]
fn integer_scales_are_chosen_by_fit() {
    expect(160, 73, 160, 72, 0); // 1:1 at >=160x73
    expect(180, 80, 160, 72, 10); // 1:1, centred
    expect(250, 110, 160, 72, 45); // 1:1, centred
    expect(100, 40, 80, 36, 10); // s=2: the reporter's short window
    expect(80, 40, 80, 36, 0); // s=2, exact fit
    expect(40, 20, 40, 18, 0); // s=4
    expect(20, 10, 20, 9, 0); // s=8
}

#[test]
fn tiny_windows_keep_the_clamped_fractional_fit() {
    // 19x9 fits no whole-number scale (s=8 needs 20x9+1): clamp, still draws.
    expect(19, 9, 17, 8, 1);
    assert!(layout(0, 40).is_none());
    assert!(layout(40, 1).is_none());
}
