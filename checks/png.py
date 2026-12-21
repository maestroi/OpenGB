#!/usr/bin/env python3
"""png.py — independent PNG reader for the milestone checks (uses Pillow, never gb-cli's own code).

Usage:
  png.py FILE              → "blank" if every pixel is one colour, else "notblank WxH K colors"
  png.py shades FILE       → one line per colour "#RRGGBB count" (most common first), then "shades: K"
  png.py cmp A B           → "identical" (exit 0) or "DIFF n pixels[...]" (exit 1); size mismatch = DIFF
  png.py grey IN OUT       → rewrite IN 1:1 as "L", each colour mapped to
                             the nearest grayscale shade 0/85/170/255 (the
                             headless screenshot palette)
  png.py down2 IN OUT      → halve IN by 2x (every 2x2 block must be one
                             colour), mapping each colour to the nearest
                             grayscale shade 0/85/170/255 (the headless
                             screenshot palette), writing OUT as "L";
                             non-uniform block or odd size exits 1, no output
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


def _nearest_shade(r, g, b):
    return min(
        (0, 85, 170, 255),
        key=lambda v: (r - v) ** 2 + (g - v) ** 2 + (b - v) ** 2,
    )


def _cmd_grey(src, dst):
    im = Image.open(src).convert("RGB")
    out = Image.new("L", im.size)
    out.putdata([_nearest_shade(*c) for c in im.getdata()])
    out.save(dst)
    print("grey: %dx%d -> %dx%d" % (im.size[0], im.size[1], out.size[0], out.size[1]))
    return 0


def _cmd_down2(src, dst):
    im = Image.open(src).convert("RGB")
    if im.size[0] % 2 or im.size[1] % 2:
        print("down2: odd size %dx%d" % im.size, file=sys.stderr)
        return 1
    px = im.load()
    out = Image.new("L", (im.size[0] // 2, im.size[1] // 2))
    opx = out.load()
    for oy in range(im.size[1] // 2):
        for ox in range(im.size[0] // 2):
            block = [px[2 * ox + dx, 2 * oy + dy] for dx in (0, 1) for dy in (0, 1)]
            if len(set(block)) != 1:
                print(
                    "down2: non-uniform 2x2 block at %d,%d" % (2 * ox, 2 * oy),
                    file=sys.stderr,
                )
                return 1
            opx[ox, oy] = _nearest_shade(*block[0])
    out.save(dst)
    print("down2: %dx%d -> %dx%d" % (im.size[0], im.size[1], out.size[0], out.size[1]))
    return 0


def main(argv):
    if len(argv) == 1:
        return _cmd_summary(argv[0])
    if len(argv) == 2 and argv[0] == "shades":
        return _cmd_shades(argv[1])
    if len(argv) == 3 and argv[0] == "cmp":
        return _cmd_cmp(argv[1], argv[2])
    if len(argv) == 3 and argv[0] == "grey":
        return _cmd_grey(argv[1], argv[2])
    if len(argv) == 3 and argv[0] == "down2":
        return _cmd_down2(argv[1], argv[2])
    print(__doc__.strip().splitlines()[1], file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
