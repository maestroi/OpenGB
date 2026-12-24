//! M4 ground truth: the 5-bit to 8-bit colour expansion cgb-acid2's README
//! fixes — `(c << 3) | (c >> 2)` per channel, "OpenGB uses this everywhere,
//! with no other colour correction" (GOAL.md). Expected values are taken
//! from the Pan Docs "Palettes" worked example: 5-bit red 16 is 8-bit $84
//! (132), 5-bit green 7 is 8-bit $39 (57); 0 and 31 are the endpoints.

#[test]
fn expand5_matches_the_documented_formula() {
    assert_eq!(gb_core::ppu::expand5(0), 0);
    assert_eq!(gb_core::ppu::expand5(7), 57); // $39, Palettes example
    assert_eq!(gb_core::ppu::expand5(16), 132); // $84, Palettes example
    assert_eq!(gb_core::ppu::expand5(31), 255);
    for c in 0..32u16 {
        assert_eq!(gb_core::ppu::expand5(c), ((c << 3) | (c >> 2)) as u8);
    }
}
