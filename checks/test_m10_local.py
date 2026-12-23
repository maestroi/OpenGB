#!/usr/bin/env python3
"""test_m10_local.py — the TDD lock on checks/m10_local.py's structural
floor judge (the re-specced M10 picture leg).

The old M10 picture leg (`openloop look` + `lookshape.py 64`) is
premise-false on the current build (NOTES.md part-3 re-verification: the
play scene's tallest shape is 82x13, the headless floor 160x51; 64 rows was
only reachable in the old a195c5e dense state), so the lead re-specced the
leg to a t6-style structural floor judge with thresholds measured on the
current build's half-block rendering (live 160x80 play capture: white
background, 109-111 non-white rows, 45-47 rows with >=64 black px).

These tests lock the verdict rules with synthetic samples so the judge
cannot pass on a dark title/copyright phase, a sparse capture, a white
field without the floor's ladder/track band, or a picture identical to the
title (Start never advanced). Run: python3 -m unittest discover -s checks
-p 'test_m10_local.py' (or python3 checks/test_m10_local.py)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from PIL import Image  # noqa: E402

import m10_local as M  # noqa: E402  (the module under test)

WHITE = (255, 255, 255)
BLACK = (0, 0, 0)


def bytes_of(im):
    return im.tobytes()


def floor_like():
    """A synthetic 160x144 floor capture: white field, 110 non-white rows,
    each holding an 80-px black run (the ladder/track band)."""
    im = Image.new("RGB", (160, 144), WHITE)
    px = im.load()
    for y in range(110):
        for x in range(80):
            px[x, y] = BLACK
    return im


def title_like():
    """A synthetic dark title phase: black field (measured: the live title
    capture's background is #000000)."""
    return Image.new("RGB", (160, 144), BLACK)


class FloorJudge(unittest.TestCase):
    def test_floor_like_passes(self):
        rows = M.floor_judge(bytes_of(floor_like()), bytes_of(title_like()),
                             "unit")
        self.assertGreaterEqual(rows, 100)

    def test_dark_background_fails(self):
        with self.assertRaises(M.CheckFail):
            M.floor_judge(bytes_of(title_like()), bytes_of(title_like()),
                          "unit")

    def test_sparse_fails(self):
        im = Image.new("RGB", (160, 144), WHITE)
        px = im.load()
        for y in range(20):  # 20 non-white rows, well under the 100 floor
            px[0, y] = BLACK
        with self.assertRaises(M.CheckFail):
            M.floor_judge(bytes_of(im), bytes_of(title_like()), "unit")

    def test_no_ladder_band_fails(self):
        im = Image.new("RGB", (160, 144), WHITE)
        px = im.load()
        for y in range(110):  # non-white rows, but only 10 black px each
            for x in range(10):
                px[x, y] = BLACK
        with self.assertRaises(M.CheckFail):
            M.floor_judge(bytes_of(im), bytes_of(title_like()), "unit")

    def test_identical_to_title_fails(self):
        got = bytes_of(floor_like())
        with self.assertRaises(M.CheckFail):
            M.floor_judge(got, got, "unit")


class Wiring(unittest.TestCase):
    def test_script_and_checks_entries_exist(self):
        root = Path(__file__).resolve().parent.parent
        self.assertTrue((root / "checks" / "m10_local.sh").is_file(),
                        "checks/m10_local.sh missing")
        checks = (root / "CHECKS.md").read_text(encoding="utf-8")
        self.assertIn("- **m10-local**", checks)
        self.assertIn(
            "- **plan M10 [ux] Release play: a fresh tester, blind to the "
            "author's** retired (superseded by `m10-local`)", checks)


if __name__ == "__main__":
    unittest.main()