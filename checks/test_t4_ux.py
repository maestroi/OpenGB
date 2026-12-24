#!/usr/bin/env python3
"""Unit-lock for checks/t4_ux.py: settle() must not depend on wall-clock
parse time, and must return the last non-blank image (catch-up pacing drops
drawn frames, so image index != game frame)."""
import importlib.util
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("t4_ux", os.path.join(HERE, "t4_ux.py"))
t4 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(t4)

A = bytes([255, 0, 0, 0, 0, 0]) * 2  # two shades -> non-blank
B = bytes([0, 255, 0, 255, 255, 255]) * 2  # two shades, different
BLANK = bytes([255, 255, 255]) * 4   # single shade -> blank by settle's rule


class SettleTests(unittest.TestCase):
    def test_duplicate_without_wall_clock_delay_settles(self):
        idx, px = t4.settle([A, B, A])
        self.assertEqual(idx, 2)
        self.assertEqual(px, A)

    def test_returns_last_nonblank_image(self):
        idx, px = t4.settle([A, B, A, B])
        self.assertEqual((idx, px), (3, B))

    def test_no_duplicate_no_settle(self):
        self.assertEqual(t4.settle([A, B]), (None, None))

    def test_blank_only_no_settle(self):
        self.assertEqual(t4.settle([BLANK, BLANK]), (None, None))


if __name__ == "__main__":
    unittest.main()
