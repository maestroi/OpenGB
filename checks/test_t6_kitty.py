#!/usr/bin/env python3
"""test_t6_kitty.py — the TDD lock on checks/t6_kitty.py's judging machinery
(T6 reproduce-harness increment). The check judges saved real-kitty window
screenshots against fresh headless references; these tests lock the verdict
rules with synthetic samples so the check cannot pass on a blank window, a
half-drawn picture, or a picture that matches neither reference:

- upscale/downscale round-trip is the identity (nearest s*s blocks collapse);
- an exact downscaled picture judges as a match;
- an all-black window ("the picture never appears") fails;
- a half-drawn picture region fails with the differing-pixel count;
- a picture matching only the OTHER reference fails (no free pass);
- compare names the first divergent pixel.

Expected shades are GOAL.md's documented greys (#FFFFFF/#AAAAAA/#555555/
#000000), not this program's output. Run: python3 -m unittest discover -s
checks -p 'test_t6_kitty.py' (or python3 checks/test_t6_kitty.py)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from PIL import Image  # noqa: E402

import t6_kitty as T  # noqa: E402  (the module under test)

SHADES = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)]


def make_ref():
    """A synthetic 160x144 'headless reference': quadrants + stripes in the
    four documented greys — a pattern no blank/half frame can mimic."""
    im = Image.new("RGB", (160, 144))
    px = im.load()
    for y in range(144):
        for x in range(160):
            if (x // 80 + y // 72) % 2 == 0:
                px[x, y] = SHADES[(x // 8 + y // 8) % 4]
            else:
                px[x, y] = SHADES[(x // 16) % 4]
    return im


def make_window(ref, s=8, half=False, black=False):
    """A synthetic kitty-window screenshot: the reference nearest-upscaled at
    the picture origin, black elsewhere (the window background)."""
    big = T.upscale(ref, s)
    win = Image.new("RGB", (160 * s + 40, 144 * s + 40), (0, 0, 0))
    if not black:
        if half:  # only the top half of the picture region is drawn
            big = big.crop((0, 0, 160 * s, 72 * s))
        win.paste(big, (0, 0))
    return win


def to_png(im, path):
    im.save(path)
    return Image.open(path).convert("RGB")  # independent readback


class JudgingTest(unittest.TestCase):
    def setUp(self):
        self.ref = make_ref()
        self.refs = [("A", self.ref.tobytes())]

    def test_roundtrip_upscale_downscale(self):
        for s in (2, 4, 8):
            big = T.upscale(self.ref, s)
            self.assertEqual(big.size, (160 * s, 144 * s))
            self.assertEqual(T.downscale(big, s), self.ref.tobytes())

    def test_exact_picture_judges_match(self):
        import tempfile

        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "win.png"
            im = to_png(make_window(self.ref), p)
            region, s = T.picture_region(im, "test")
            self.assertEqual(s, 8)
            self.assertEqual(T.judge(region, s, self.refs), "A")

    def test_blank_window_never_appears_fails(self):
        import tempfile

        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "win.png"
            im = to_png(make_window(self.ref, black=True), p)
            with self.assertRaises(T.CheckFail) as cm:
                T.picture_region(im, "test")
            self.assertIn("never appears", str(cm.exception))

    def test_uniform_white_boot_phase_passes_to_judge(self):
        # The game's blank boot screen is uniform WHITE (shade 0 is the
        # lightest grey) — a drawn frame, not the defect's black window.
        import tempfile

        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "win.png"
            white = Image.new("RGB", (160, 144), (255, 255, 255))
            im = to_png(make_window(white), p)
            region, s = T.picture_region(im, "test")  # no fail
            self.assertEqual(T.judge(region, s, [("white", white.tobytes())]),
                             "white")
            with self.assertRaises(T.CheckFail):  # uniform white vs a dark ref
                T.judge(region, s, self.refs)

    def test_half_drawn_fails_with_count(self):
        import tempfile

        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "win.png"
            im = to_png(make_window(self.ref, half=True), p)
            region, s = T.picture_region(im, "test")
            with self.assertRaises(T.CheckFail) as cm:
                T.judge(region, s, self.refs)
            msg = str(cm.exception)
            self.assertIn("differ", msg)
            # half the picture rows are black: ~half of 160*144 px differ
            n = int(msg.split("px differ")[0].split()[-1])
            self.assertGreater(n, 160 * 144 // 4)

    def test_other_reference_only_fails(self):
        import tempfile

        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "win.png"
            other = Image.new("RGB", (160, 144))  # a second, non-blank phase
            px = other.load()
            for y in range(144):
                for x in range(160):
                    px[x, y] = SHADES[(x // 8 + y // 8 + 1) % 4]
            im = to_png(make_window(other), p)
            region, s = T.picture_region(im, "test")
            with self.assertRaises(T.CheckFail):
                T.judge(region, s, self.refs)  # matches neither ref A nor black

    def test_floor_judge_passes_four_shade_tall_picture(self):
        floor = Image.new("RGB", (160, 144))
        px = floor.load()
        for y in range(144):
            for x in range(160):
                px[x, y] = SHADES[(x // 16 + y // 16) % 4]
        title = Image.new("RGB", (160, 144), (255, 255, 255))
        T.floor_judge(T.downscale(T.upscale(floor, 8), 8),
                      T.downscale(T.upscale(title, 8), 8), "play")

    def test_floor_judge_rejects_title_like_picture(self):
        # Title phase A: two shades, 14 non-white rows — not a floor.
        title = Image.new("RGB", (160, 144), (255, 255, 255))
        px = title.load()
        for y in range(14):
            px[10, y] = (0, 0, 0)
        other = Image.new("RGB", (160, 144), (255, 255, 255))
        with self.assertRaises(T.CheckFail):
            T.floor_judge(T.downscale(T.upscale(title, 8), 8),
                          T.downscale(T.upscale(other, 8), 8), "play")

    def test_floor_judge_rejects_picture_unchanged_from_title(self):
        floor = Image.new("RGB", (160, 144))
        px = floor.load()
        for y in range(144):
            for x in range(160):
                px[x, y] = SHADES[(x // 16 + y // 16) % 4]
        got = T.downscale(T.upscale(floor, 8), 8)
        with self.assertRaises(T.CheckFail):
            T.floor_judge(got, got, "play")  # Start never advanced the game

    def test_compare_names_first_divergent_pixel(self):
        want = self.ref.tobytes()
        got = bytearray(want)
        p = (10 * 160 + 7) * 3
        got[p] ^= 0xFF
        with self.assertRaises(T.CheckFail) as cm:
            T.compare("x", bytes(got), want)
        msg = str(cm.exception)
        self.assertIn("1 px differ", msg)
        self.assertIn("row 10 col 7", msg)


if __name__ == "__main__":
    unittest.main()
