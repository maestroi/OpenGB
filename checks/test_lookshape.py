#!/usr/bin/env python3
"""test_lookshape.py — the structural gate checks/m8.sh judges a terminal
capture with: `openloop look` (no reference) must report the full 160x144 frame
and at least one shape at least MIN_HEIGHT rows tall (a tiled floor has tall
walls; a blank capture is rejected by look, garbage has only small shapes).
Fixture lines are real `openloop look` output. Run: python3 checks/test_lookshape.py
"""
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
LOOKSHAPE = os.path.join(HERE, "lookshape.py")

FLOOR = """look: out.png, panels left to right: ours
frame 160x144, background #000000, 196 shapes
  57x126 #ffffff at x=0..56 y=0..125, 3622 px
  57x126 #ffffff at x=103..159 y=0..125, 3622 px
  14x14 #ffffff at x=65..78 y=81..94, 192 px
  ... 181 smaller shapes
"""
SMALL = """frame 160x144, background #ffffff, 4 shapes
  8x8 #000000 at x=1..8 y=1..8, 64 px
  8x8 #000000 at x=9..16 y=1..8, 64 px
"""
NOSIZE = """look: out.png, panels left to right: ours
  57x126 #ffffff at x=0..56 y=0..125, 3622 px
"""
WRONGSIZE = """frame 160x146, background #ffffff, 28 shapes
  57x126 #ffffff at x=0..56 y=0..125, 3622 px
"""
TWOFAMES = FLOOR + "frame 160x144, background #ffffff, 1 shapes\n"


def run(text, *args):
    with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False) as f:
        f.write(text)
        path = f.name
    try:
        return subprocess.run(
            [sys.executable, LOOKSHAPE, path] + list(args),
            capture_output=True, text=True,
        ).returncode
    finally:
        os.unlink(path)


class Lookshape(unittest.TestCase):
    def test_passes_full_frame_with_tall_shape(self):
        self.assertEqual(run(FLOOR, "64"), 0)

    def test_fails_when_no_shape_is_tall_enough(self):
        self.assertEqual(run(SMALL, "64"), 1)

    def test_fails_without_frame_line(self):
        self.assertEqual(run(NOSIZE, "64"), 1)

    def test_fails_on_wrong_frame_size(self):
        self.assertEqual(run(WRONGSIZE, "64"), 1)

    def test_fails_on_duplicated_frame_line(self):
        self.assertEqual(run(TWOFAMES, "64"), 1)

    def test_height_argument_is_used(self):
        # the 126-row walls pass a 64 gate but not a 130 gate
        self.assertEqual(run(FLOOR, "130"), 1)


if __name__ == "__main__":
    unittest.main(verbosity=2)
