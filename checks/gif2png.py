#!/usr/bin/env python3
"""gif2png.py — extract one frame of a GIF as a PNG (Pillow, independent of
gb-cli), optionally cropping to the top ROWS rows.

usage: gif2png.py GIF FRAME OUT.png [--crop ROWS]
"""
import sys

from PIL import Image


def main(argv):
    crop = None
    if len(argv) == 5 and argv[3] == "--crop":
        src, frame_s, out, crop = argv[0], argv[1], argv[2], int(argv[4])
    elif len(argv) == 3:
        src, frame_s, out = argv
    else:
        print("usage: gif2png.py GIF FRAME OUT.png [--crop ROWS]", file=sys.stderr)
        return 2
    try:
        im = Image.open(src)
        n = getattr(im, "n_frames", 1)
        frame = int(frame_s)
        if frame < 0 or frame >= n:
            print("gif2png: frame %d out of range (0..%d)" % (frame, n - 1),
                  file=sys.stderr)
            return 1
        im.seek(frame)
        im = im.convert("RGB")
        if crop is not None:
            if crop <= 0 or crop > im.size[1]:
                print("gif2png: bad crop %d (height %d)" % (crop, im.size[1]),
                      file=sys.stderr)
                return 1
            im = im.crop((0, 0, im.size[0], crop))
        im.save(out)
    except (OSError, ValueError) as e:
        print("gif2png: %s" % e, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
