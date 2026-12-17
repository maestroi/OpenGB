#!/usr/bin/env python3
"""lookgate.py — gate `openloop look` output for the milestone checks.

usage: lookgate.py LOOK_OUTPUT [--min PCT]
  default  : exit 0 only when exactly one line of the form
             'reference WxH: X of Y frame pixels agree lit/unlit (...)' has X == Y
  --min PCT: exit 0 only when X/Y*100 >= PCT (same single-line requirement)
Anything else (no/duplicate/unparsable line, zero pixels) exits 1.
`openloop look` exits 0 even when pixels disagree, so the checks gate on the
parsed numbers, not on look's exit code.
"""
import re
import sys

PAT = re.compile(r"^reference \d+x\d+: (\d+) of (\d+) frame pixels agree")


def main(argv):
    min_pct = None
    if len(argv) == 3 and argv[1] == "--min":
        path, min_pct = argv[0], float(argv[2])
    elif len(argv) == 1:
        path = argv[0]
    else:
        print("usage: lookgate.py FILE [--min PCT]", file=sys.stderr)
        return 2
    hits = []
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            m = PAT.match(line)
            if m:
                hits.append((int(m.group(1)), int(m.group(2))))
    if len(hits) != 1:
        print("lookgate: %d agree lines in %s (want 1)" % (len(hits), path))
        return 1
    x, y = hits[0]
    if y <= 0:
        print("lookgate: zero frame pixels in %s" % path)
        return 1
    pct = 100.0 * x / y
    if min_pct is None:
        if x != y:
            print("lookgate: %d of %d frame pixels agree (%.1f%%), want all" % (x, y, pct))
            return 1
    elif pct < min_pct:
        print("lookgate: %.1f%% of frame pixels agree, want >= %.1f%%" % (pct, min_pct))
        return 1
    print("lookgate: ok (%d of %d agree, %.1f%%)" % (x, y, pct))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
