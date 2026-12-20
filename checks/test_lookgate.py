#!/usr/bin/env python3
"""test_lookgate.py — the gate checks/m4.sh and checks/m8.sh judge terminal
captures with. Fixtures are real `openloop look` output lines (format taken
from the tool itself); the gate must pass only a full (or >=min%) agreement.
Run: python3 checks/test_lookgate.py
"""
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
LOOKGATE = os.path.join(HERE, "lookgate.py")

FULL = "reference 160x144: 23040 of 23040 frame pixels agree lit/unlit (100.0%)"
ONE_OFF = "reference 160x144: 23038 of 23040 frame pixels agree lit/unlit (100.0%)"
HALF = "reference 160x144: 12849 of 23040 frame pixels agree lit/unlit (55.8%)"
CROP = "reference 160x126: 19800 of 20160 frame pixels agree lit/unlit (98.2%)"


def run(text, *args):
    with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False) as f:
        f.write(text)
        path = f.name
    try:
        return subprocess.run(
            [sys.executable, LOOKGATE, path] + list(args),
            capture_output=True, text=True,
        ).returncode
    finally:
        os.unlink(path)


class Lookgate(unittest.TestCase):
    def test_strict_passes_full_agreement(self):
        self.assertEqual(run(FULL), 0)

    def test_strict_fails_one_pixel_off(self):
        self.assertEqual(run(ONE_OFF), 1)

    def test_strict_fails_blank_capture_rejection(self):
        # a blank capture makes look refuse the frame: no agree line at all
        self.assertEqual(run("cap.txt: not a PPM, PNG, GIF or a terminal capture drawn with \u2580 \u2584 \u2588\n"), 1)

    def test_min_passes_above_threshold(self):
        self.assertEqual(run(CROP, "--min", "97"), 0)

    def test_min_fails_below_threshold(self):
        self.assertEqual(run(HALF, "--min", "97"), 1)

    def test_min_still_fails_one_pixel_off_when_min_low(self):
        # 23038/23040 = 99.99% >= 97, so --min 97 passes it; strict must not
        self.assertEqual(run(ONE_OFF, "--min", "97"), 0)
        self.assertEqual(run(ONE_OFF), 1)

    def test_fails_on_missing_or_duplicated_agree_line(self):
        self.assertEqual(run(FULL + "\n" + FULL), 1)
        self.assertEqual(run("frame 160x144, background #ffffff, 27 shapes\n"), 1)

    def test_fails_on_garbage_line(self):
        self.assertEqual(run("reference 160x144: of frame pixels agree\n"), 1)


if __name__ == "__main__":
    unittest.main(verbosity=2)
