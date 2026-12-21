#!/usr/bin/env python3
"""Tests for checks/png.py — the independent PNG reader used by the milestone checks.

Run: python3 checks/test_png.py
Ground truth: images built here with Pillow (independent of opengb) and exact
expected outputs; every assertion compares against those exact values.
"""
import os
import subprocess
import sys
import tempfile
import unittest

from PIL import Image

PNG = os.path.join(os.path.dirname(os.path.abspath(__file__)), "png.py")


def run(*args):
    p = subprocess.run([sys.executable, PNG, *args], capture_output=True, text=True)
    return p.returncode, p.stdout


def write_png(path, pixels, size):
    im = Image.new("RGB", size)
    im.putdata(pixels)
    im.save(path)


class PngHelper(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="pngtest")

    def path(self, name):
        return os.path.join(self.tmp, name)

    def test_blank_single_colour(self):
        p = self.path("blank.png")
        write_png(p, [(0xAA, 0xAA, 0xAA)] * (160 * 144), (160, 144))
        rc, out = run(p)
        self.assertEqual(rc, 0)
        self.assertEqual(out.strip(), "blank")

    def test_notblank_reports_exact_size_and_colour_count(self):
        p = self.path("two.png")
        write_png(p, [(0xFF, 0, 0), (0, 0xFF, 0)], (2, 1))
        rc, out = run(p)
        self.assertEqual(rc, 0)
        self.assertEqual(out.strip().splitlines()[0], "notblank 2x1 2 colors")

    def test_shades_lists_exact_colours_and_counts(self):
        p = self.path("shades.png")
        write_png(p, [(0xFF, 0, 0), (0xFF, 0, 0), (0, 0xFF, 0)], (3, 1))
        rc, out = run("shades", p)
        self.assertEqual(rc, 0)
        lines = out.strip().splitlines()
        self.assertEqual(lines, ["#FF0000 2", "#00FF00 1", "shades: 2"])

    def test_cmp_identical(self):
        a, b = self.path("a.png"), self.path("b.png")
        write_png(a, [(1, 2, 3)] * 4, (2, 2))
        write_png(b, [(1, 2, 3)] * 4, (2, 2))
        rc, out = run("cmp", a, b)
        self.assertEqual(rc, 0)
        self.assertEqual(out.strip(), "identical")

    def test_cmp_one_pixel_different(self):
        a, b = self.path("a.png"), self.path("b.png")
        write_png(a, [(0, 0, 0)] * 4, (2, 2))
        write_png(b, [(0, 0, 0), (0, 0, 1), (0, 0, 0), (0, 0, 0)], (2, 2))
        rc, out = run("cmp", a, b)
        self.assertEqual(rc, 1)
        self.assertIn("DIFF 1 pixel", out)

    def test_cmp_size_mismatch_fails(self):
        a, b = self.path("a.png"), self.path("b.png")
        write_png(a, [(0, 0, 0)] * 4, (2, 2))
        write_png(b, [(0, 0, 0)] * 6, (3, 2))
        rc, out = run("cmp", a, b)
        self.assertEqual(rc, 1)
        self.assertIn("DIFF", out)

    def test_down2_uniform_blocks_map_reference_palette_to_grey(self):
        # 4x4: four uniform 2x2 blocks in the DMG palette of
        # screenshots/title.png (320x288, 2x the native frame).
        src = self.path("ref.png")
        out = self.path("ref160.png")
        pixels = []
        for y in range(4):
            for x in range(4):
                block = [(8, 24, 32), (224, 248, 208), (136, 192, 112), (52, 104, 86)][
                    (y // 2) * 2 + (x // 2)
                ]
                pixels.append(block)
        write_png(src, pixels, (4, 4))
        rc, stdout = run("down2", src, out)
        self.assertEqual(rc, 0)
        self.assertEqual(stdout.strip(), "down2: 4x4 -> 2x2")
        self.assertEqual(
            list(Image.open(out).convert("RGB").getdata()),
            [(0, 0, 0), (255, 255, 255), (170, 170, 170), (85, 85, 85)],
        )

    def test_down2_nonuniform_block_fails_and_writes_nothing(self):
        src = self.path("bad.png")
        out = self.path("bad160.png")
        write_png(src, [(0, 0, 0), (0, 0, 0), (0, 0, 0), (255, 255, 255)], (2, 2))
        rc, _ = run("down2", src, out)
        self.assertEqual(rc, 1)
        self.assertFalse(os.path.exists(out))

    def test_down2_odd_size_fails(self):
        src = self.path("odd.png")
        out = self.path("odd160.png")
        write_png(src, [(0, 0, 0)] * 3, (3, 1))
        rc, _ = run("down2", src, out)
        self.assertEqual(rc, 1)
        self.assertFalse(os.path.exists(out))

    def test_grey_maps_reference_palette_to_shades(self):
        # screenshot1.bmp (160x144) uses the DMG palette; the headless
        # screenshot palette is 0/85/170/255 grayscale. grey maps each
        # colour to the nearest shade, 1:1 (no downscaling).
        src = self.path("tobu-ref.png")
        out = self.path("tobu-grey.png")
        write_png(src, [(8, 24, 32), (52, 104, 86), (136, 192, 112), (224, 248, 208)], (4, 1))
        rc, stdout = run("grey", src, out)
        self.assertEqual(rc, 0)
        self.assertEqual(stdout.strip(), "grey: 4x1 -> 4x1")
        self.assertEqual(
            list(Image.open(out).convert("RGB").getdata()),
            [(0, 0, 0), (85, 85, 85), (170, 170, 170), (255, 255, 255)],
        )

    def test_grey_leaves_grayscale_unchanged(self):
        src = self.path("grey-in.png")
        out = self.path("grey-out.png")
        write_png(src, [(0, 0, 0), (85, 85, 85), (170, 170, 170), (255, 255, 255)], (4, 1))
        rc, _ = run("grey", src, out)
        self.assertEqual(rc, 0)
        self.assertEqual(list(Image.open(out).convert("RGB").getdata()),
                         [(0, 0, 0), (85, 85, 85), (170, 170, 170), (255, 255, 255)])

    def test_palette_mode_read_back(self):
        p = self.path("pal.png")
        im = Image.new("P", (2, 1))
        im.putpalette([255, 0, 0, 0, 255, 0] + [0] * 762)
        im.putdata([0, 1])
        im.save(p)
        rc, out = run("shades", p)
        self.assertEqual(rc, 0)
        self.assertEqual(out.strip().splitlines(), ["#FF0000 1", "#00FF00 1", "shades: 2"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
