#!/usr/bin/env python3
"""png.py — independent PNG reader for the milestone checks (uses Pillow, never gb-cli's own code).

Usage:
  png.py FILE              → "blank" if every pixel is one colour, else "notblank WxH K colors"
  png.py shades FILE       → one line per colour "#RRGGBB count" (most common first), then "shades: K"
  png.py cmp A B           → "identical" (exit 0) or "DIFF n pixels[...]" (exit 1); size mismatch = DIFF
"""
import sys
from collections import Counter

from PIL import Image


def _pixels(path):
    im = Image.open(path)
    im = im.convert("RGB")
    return im.size, list(im.getdata())


def _blank(path):
    size, data = _pixels(path)
    return len(set(data)) <= 1


def _cmd_summary(path):
    size, data = _pixels(path)
    colors = len(set(data))
    if colors <= 1:
        print("blank")
    else:
        print("notblank %dx%d %d colors" % (size[0], size[1], colors))
    return 0


def _cmd_shades(path):
    _, data = _pixels(path)
    counts = Counter(data)
    for color, n in sorted(counts.items(), key=lambda kv: -kv[1]):
        print("#%02X%02X%02X %d" % (color[0], color[1], color[2], n))
    print("shades: %d" % len(counts))
    return 0


def _cmd_cmp(a, b):
    (sa, da), (sb, db) = _pixels(a), _pixels(b)
    if sa != sb or da != db:
        n = 0 if sa != sb else sum(1 for x, y in zip(da, db) if x != y)
        print("DIFF %d pixel%s (sizes %dx%d vs %dx%d)" % (n, "" if n == 1 else "s", sa[0], sa[1], sb[0], sb[1]))
        return 1
    print("identical")
    return 0


def main(argv):
    if len(argv) == 1:
        return _cmd_summary(argv[0])
    if len(argv) == 2 and argv[0] == "shades":
        return _cmd_shades(argv[1])
    if len(argv) == 3 and argv[0] == "cmp":
        return _cmd_cmp(argv[1], argv[2])
    print(__doc__.strip().splitlines()[1], file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
