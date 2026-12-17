#!/usr/bin/env python3
"""test_gif2png.py — checks/gif2png.py extracts a frame of the pinned Libbet
reference gif (test-roms/libbet.gif, sha1 in fetch-test-roms.sh) as a PNG the
checks compare against. Expected values from Pillow's own decode of the gif
and from the title screen's white background (REFERENCES.md picture).
Run: python3 checks/test_gif2png.py
"""
import os
import subprocess
import sys
import tempfile
import unittest

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
GIF2PNG = os.path.join(HERE, "gif2png.py")
GIF = os.path.join(REPO, "test-roms", "libbet.gif")


def run(*args):
    return subprocess.run([sys.executable, GIF2PNG] + list(args),
                          capture_output=True, text=True)


@unittest.skipUnless(os.path.exists(GIF), "run ./checks/fetch-test-roms.sh first")
class Gif2png(unittest.TestCase):
    def test_frame0_is_the_title_screen_white_background(self):
        with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as f:
            out = f.name
        try:
            r = run(GIF, "0", out)
            self.assertEqual(r.returncode, 0, r.stderr)
            im = Image.open(out).convert("RGB")
            self.assertEqual(im.size, (160, 144))
            # the gif's palette background is 248,248,248 (Pillow's own decode)
            self.assertEqual(im.getpixel((0, 0)), (248, 248, 248))
            # independent reader agrees on the same pixel
            self.assertEqual(Image.open(GIF).convert("RGB").getpixel((0, 0)),
                             (248, 248, 248))
        finally:
            os.unlink(out)

    def test_crop_keeps_only_top_rows(self):
        with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as f:
            out = f.name
        try:
            r = run(GIF, "579", out, "--crop", "126")
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(Image.open(out).size, (160, 126))
        finally:
            os.unlink(out)

    def test_frame_out_of_range_fails(self):
        with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as f:
            out = f.name
        try:
            r = run(GIF, "99999", out)
            self.assertNotEqual(r.returncode, 0)
        finally:
            if os.path.exists(out):
                os.unlink(out)


if __name__ == "__main__":
    unittest.main(verbosity=2)
