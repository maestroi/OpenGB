#!/usr/bin/env python3
"""lookshape.py — structural gate on `openloop look` output (no reference).

usage: lookshape.py LOOK_OUTPUT MIN_HEIGHT
Exit 0 only when the output has exactly one 'frame WxH' line with WxH == 160x144
and at least one shape line with height >= MIN_HEIGHT. Anything else exits 1:
look rejects a blank capture outright, and garbage draws only small shapes.
"""
import re
import sys

FRAME = re.compile(r"^frame (\d+)x(\d+),")
SHAPE = re.compile(r"^\s+(\d+)x(\d+) #[0-9a-fA-F]{6} at ")


def main(argv):
    if len(argv) != 2:
        print("usage: lookshape.py FILE MIN_HEIGHT", file=sys.stderr)
        return 2
    path, min_h = argv[0], int(argv[1])
    frames = []
    tall = 0
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            m = FRAME.match(line)
            if m:
                frames.append((int(m.group(1)), int(m.group(2))))
                continue
            s = SHAPE.match(line)
            if s and int(s.group(2)) >= min_h:
                tall += 1
    if len(frames) != 1:
        print("lookshape: %d frame lines in %s (want 1)" % (len(frames), path))
        return 1
    w, h = frames[0]
    if (w, h) != (160, 144):
        print("lookshape: frame is %dx%d, want 160x144" % (w, h))
        return 1
    if tall < 1:
        print("lookshape: no shape at least %d rows tall in %s" % (min_h, path))
        return 1
    print("lookshape: ok (160x144 frame, %d shape(s) >= %d rows)" % (tall, min_h))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
