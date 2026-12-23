#!/usr/bin/env python3
"""m10_local.py — the structural floor judge for the m10-local picture leg.

The M10 done-gate's old picture leg (`openloop look` + `lookshape.py 64`)
is premise-false on the current build: the play scene's tallest shape is
82x13 and the headless floor's tallest component 160x51 (NOTES.md part-3
re-verification; 64 rows was only reachable in the old a195c5e dense
160x128 state). The lead re-specced the leg to a t6-style structural floor
judge (the one checks/t6_kitty.py uses) with thresholds measured on the
current build's half-block rendering of the tutorial floor: a live
160x80 `openloop play` capture downscaled to 160x144 has a white
background (the title/copyright phases are #000000), 98-111 non-white
rows, and 45-49 rows carrying >=64 black px across three boots (the
floor's ladder/track
band; the headless 4-shade floor's 2-colour projection shows the same
ladder at y=1..37/89..125).

usage: m10_local.py PLAY_PNG TITLE_PNG
PLAY_PNG/TITLE_PNG are `openloop look` outputs of the fresh-clone play
capture and title capture. Exit 0 only when the play capture is the floor.
"""
import sys

from PIL import Image

WHITE = (255, 255, 255)
BLACK = (0, 0, 0)
MIN_ROWS = 90        # measured 98-111 across three boots on the current build
MIN_LADDER_ROWS = 36  # measured 45-49 rows with >=64 black px (margin under the min)
LADDER_PX = 64


class CheckFail(Exception):
    pass


def floor_judge(got, title, name):
    """Judge a 160x144 RGB capture (bytes) as the tutorial floor, not a
    static phase. Structural, t6-style: white field (the title/copyright
    phases are dark), >=MIN_ROWS non-white rows, >=MIN_LADDER_ROWS rows
    with >=LADDER_PX black px (the floor's ladder/track band — a white
    field without it is not the floor), and the picture must differ from
    the title screenshot (Start advanced the game). Returns the row count.
    """
    im = Image.frombytes("RGB", (160, 144), got)
    colors = im.getcolors(1 << 24) or []
    if not colors:
        raise CheckFail("%s: empty capture" % name)
    bg = max(colors)[1]
    if bg != WHITE:
        raise CheckFail("%s: background is #%02X%02X%02X, want white — the "
                        "title/copyright phases are dark, the floor is a "
                        "white field" % (name, *bg))
    rows = sum(1 for y in range(144)
               if min(im.crop((0, y, 160, y + 1)).getdata()) < WHITE)
    if rows < MIN_ROWS:
        raise CheckFail("%s: floor picture covers %d non-white rows, want "
                        ">=%d (blank or a phase that never reached the "
                        "floor)" % (name, rows, MIN_ROWS))
    ladder = sum(1 for y in range(144)
                 if sum(1 for x in range(160)
                        if im.getpixel((x, y)) == BLACK) >= LADDER_PX)
    if ladder < MIN_LADDER_ROWS:
        raise CheckFail("%s: only %d rows carry the floor's ladder/track "
                        "band (>=%d black px), want >=%d"
                        % (name, ladder, LADDER_PX, MIN_LADDER_ROWS))
    if got == title:
        raise CheckFail("%s: picture is identical to the title screenshot — "
                        "Start did not advance the game" % name)
    return rows


def main(argv):
    argv = argv[1:]
    if len(argv) != 2:
        print("usage: m10_local.py PLAY_PNG TITLE_PNG", file=sys.stderr)
        return 2
    play = Image.open(argv[0]).convert("RGB").resize((160, 144), Image.BOX)
    title = Image.open(argv[1]).convert("RGB").resize((160, 144), Image.BOX)
    try:
        rows = floor_judge(play.tobytes(), title.tobytes(), "m10-local")
    except CheckFail as e:
        print("m10-local: FAIL — %s" % e, file=sys.stderr)
        return 1
    print("m10-local: floor picture judged structural (white field, %d "
          "non-white rows, ladder band present, differs from the title)"
          % rows)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))