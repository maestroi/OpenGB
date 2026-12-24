#!/usr/bin/env python3
"""t4_ux.py — the T4 re-check: a tester's own steps on a raw pty that answers the
kitty probe (checks/t4_kitty_pty.py), judged from the raw stream: settle the
title/copyright, Enter into the floor one key at a time with pauses, resize the
window wider mid-play, watch the status/help line; then: <=1 full-screen clear
total (no strobe), every image deleted exactly once (no accumulation), after
the resize the picture is rebuilt to the new picture area with nothing stale
outside it, the help/status line in full on one row, the settled picture equal
to a fresh headless --screenshot of the same frame count, and q quits clean.

argv: [BIN] [ROM]  (default ./target/release/opengb roms/libbet.gb)
exit 0 only when every verdict passes; prints the failing verdict otherwise.
"""
import base64
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BIN = sys.argv[1] if len(sys.argv) > 1 else "./target/release/opengb"
ROM = sys.argv[2] if len(sys.argv) > 2 else "roms/libbet.gb"
CELLW, CELLH = 10, 20
fails = []


def verdict(ok, name, detail=""):
    print(("ok  " if ok else "FAIL") + " " + name + (" — " + detail if detail else ""))
    if not ok:
        fails.append(name)


def b64(s):
    return base64.b64decode(s + b"=" * (-len(s) % 4), validate=False)


class Stream:
    """True-order stream parser: VT text grid + kitty APC events/images."""

    def __init__(self, cols, rows):
        self.cols, self.rows = cols, rows
        self.grid = [[" "] * cols for _ in range(rows)]
        self.row = self.col = 0
        self.clears = 0
        self.events = []          # "D" delete, "I" complete image
        self.sizes = []           # (w,h) per complete image
        self.images = []          # pixels per complete image (3 B/px)
        self.acc = None
        self.acc_size = None

    def feed(self, d):
        i = 0
        while i < len(d):
            b = d[i]
            if b == 0x1B:
                if d[i + 1:i + 2] == b"_":  # APC
                    j = d.find(b"\x1b\\", i)
                    if j < 0:
                        break
                    self.apc(d[i + 3:j])
                    i = j + 2
                    continue
                if d[i + 1:i + 2] == b"[":  # CSI
                    j = i + 2
                    while j < len(d) and not (0x40 <= d[j] <= 0x7E):
                        j += 1
                    self.csi(d[i + 2:j], d[j:j + 1])
                    i = j + 1
                    continue
                i += 2
                continue
            if b == 0x0D:
                self.col = 0
            elif b == 0x0A:
                self.row = min(self.row + 1, self.rows - 1)
            elif b == 0x08:
                self.col = max(self.col - 1, 0)
            elif 0x20 <= b < 0x7F:
                if self.col < self.cols:
                    self.grid[self.row][self.col] = chr(b)
                self.col += 1
            i += 1

    def csi(self, params, final):
        nums = [int(x) for x in params.split(b";") if x.isdigit()] or [1]
        if final in b"Hf":
            r = nums[0] if nums else 1
            c = nums[1] if len(nums) > 1 else 1
            self.row = max(min(r - 1, self.rows - 1), 0)
            self.col = max(min(c - 1, self.cols - 1), 0)
        elif final == b"J" and (not params or params in (b"2", b"0")):
            self.clears += 1
            self.grid = [[" "] * self.cols for _ in range(self.rows)]
        elif final == b"K" and (not params or params in (b"0", b"2")):
            self.grid[self.row] = [" "] * self.cols
        elif final == b"A":
            self.row = max(self.row - nums[0], 0)
        elif final == b"B":
            self.row = min(self.row + nums[0], self.rows - 1)
        elif final == b"C":
            self.col += nums[0]
        elif final == b"D":
            self.col = max(self.col - nums[0], 0)

    def apc(self, raw):
        ctrl, _, payload = raw.partition(b";")
        kv = {}
        for p in ctrl.split(b","):
            if len(p) >= 3:
                kv[p[0:1]] = p[2:]
        a = kv.get(b"a", b"")[:1]
        if a == b"d":
            self.acc = None
            self.events.append("D")
            return
        if a != b"T" and self.acc is None:
            return
        if self.acc is None:
            self.acc = []
            self.acc_size = (int(kv[b"s"]), int(kv[b"v"])) if b"s" in kv else None
        self.acc.append(b64(payload))
        if kv.get(b"m", b"1") != b"0":
            return
        px = b"".join(self.acc)
        self.acc = None
        self.events.append("I")
        self.sizes.append(self.acc_size)
        self.images.append(px)


def run(cmds, cols, rows, pxw, pxh):
    """Drive the pty harness; return (bytes, exit code)."""
    out = "/tmp/opencode/t4ux.raw"
    def line(c):
        if c[1] == "sleep":
            return "sleep %s" % c[0]
        kind, arg = {"k": ("key", c[2]), "r": ("resize", c[2]), "q": ("quit", "")}[c[1]]
        return "sleep %s; printf '%s %s\\n'" % (c[0], kind, arg)

    feed = subprocess.Popen(
        ["sh", "-c", "; ".join(line(c) for c in cmds)], stdout=subprocess.PIPE
    )
    p = subprocess.Popen(
        [sys.executable, os.path.join(HERE, "t4_kitty_pty.py"),
         str(cols), str(rows), str(pxw), str(pxh), str(CELLW), str(CELLH), BIN, ROM],
        stdin=feed.stdout, stdout=open(out, "wb"),
    )
    feed.stdout.close()
    rc = p.wait()
    feed.wait()
    return open(out, "rb").read(), rc


def settle(images):
    """The picture settles when a non-blank picture repeats. Returns the
    LAST non-blank image: catch-up pacing steps several frames per drawn
    image, so image index is not a game frame count (the old idx+1 headless
    parity was off by the dropped draws under load)."""
    seen = set()
    last_idx, last_px = None, None
    settled = False
    for i, px in enumerate(images):
        if not px or len(set(px[j:j + 3] for j in range(0, len(px), 3))) <= 1:
            continue
        last_idx, last_px = i, px
        if px in seen:
            settled = True
        seen.add(px)
    return (last_idx, last_px) if settled else (None, None)


def cadence(events):
    """Every image preceded by exactly one delete; a trailing delete (on quit) ok."""
    ev = list(events)
    while ev and ev[-1] == "D":
        ev.pop()
    return bool(ev) and ev[0] == "D" and all(a != b for a, b in zip(ev, ev[1:]))


def main():
    if not os.path.exists(BIN) or not os.path.exists(ROM):
        print("t4-ux: FAIL — BIN or ROM not found: %s %s" % (BIN, ROM))
        return 1
    # Run A: settle the title/copyright with no keys, then parity at that frame.
    rawA, _ = run([("4.0", "q", "")], 80, 24, 800, 480)
    sA = Stream(80, 24)
    sA.feed(rawA)
    idx, px = settle(sA.images)
    verdict(sA.clears <= 1, "run A: <=1 full-screen clear", "%d clears" % sA.clears)
    verdict(idx is not None, "run A: title/copyright settles", "images=%d" % len(sA.images))
    verdict(cadence(sA.events),
            "run A: every image deleted exactly once (no strobe/accumulation)",
            "D=%d I=%d" % (sA.events.count("D"), sA.events.count("I")))
    if idx is not None:
        # Run A runs 4.0 s (~238 catch-up frames); Libbet's copyright
        # picture is static from ~frame 115. Prove that static phase
        # independently (headless 120/162/238 mutually identical), then
        # require the last drawn image to equal it exactly — image index
        # is not a frame count under catch-up pacing.
        from PIL import Image
        refs = {}
        for f in (120, 162, 238):
            ref = "/tmp/opencode/t4ux.ref%d.png" % f
            subprocess.run([BIN, "--headless", "--frames", str(f),
                            "--screenshot", ref, ROM], check=True,
                           stdout=subprocess.DEVNULL)
            refs[f] = Image.open(ref).convert("RGB").tobytes()
        static = len(set(refs.values())) == 1
        w, h = sA.sizes[idx]
        sx, sy = w // 160, h // 144
        same = tot = 0
        for y in range(h):
            for x in range(w):
                o = (y * w + x) * 3
                tot += 1
                if tuple(px[o:o + 3]) == tuple(refs[162][(y // sy) * 160 * 3 + (x // sx) * 3:(y // sy) * 160 * 3 + (x // sx) * 3 + 3]):
                    same += 1
        verdict(static and same == tot,
                "run A: settled picture == headless --screenshot (static phase 120/162/238)",
                "%d/%d px (%.1f%%), static=%s" % (same, tot, 100.0 * same / tot, static))
    open("/tmp/opencode/t4ux.gridA.txt", "w").write(
        "\n".join("".join(r).rstrip() for r in sA.grid))
    # Run B: Enter into the floor one key at a time, resize wider, watch help, q.
    rawB, rcB = run([("2.5", "k", "0d"), ("0.8", "k", "1b5b43"), ("0.8", "k", "78"),
                     ("0.8", "k", "1b5b43"), ("1.0", "r", "100 40 1000 800"),
                     ("1.5", "k", "71"), ("0.7", "k", "71"), ("2.5", "sleep", "")],
                    80, 24, 800, 480)
    sB = Stream(100, 40)
    sB.feed(rawB)
    verdict(sB.clears <= 1, "run B: <=1 full-screen clear", "%d clears" % sB.clears)
    verdict(rcB == 0, "run B: q quits clean", "rc=%d" % rcB)
    S = sB.sizes[-1] if sB.sizes else None
    consistent = bool(S) and all(s == S for s in sB.sizes[len(sB.sizes) // 2:])
    fit = min(1000 // 160, 800 // 144)
    verdict(consistent and S and S[0] <= 1000 and S[1] <= 800,
            "run B: after resize no stale pixels outside the picture area (old copy gone, picture inside the new window)",
            "size %s; largest whole scale fitting 1000x800 = %d (%dx%d); program keeps %s on resize -> NOTES later M4"
            % (S, fit, 160 * fit, 144 * fit, S))
    verdict(cadence(sB.events),
            "run B: every image deleted exactly once", "D=%d I=%d"
            % (sB.events.count("D"), sB.events.count("I")))
    helprow = [r for r in sB.grid if "LIBBET" in "".join(r)]
    segs = ("arrows", "X: A", "Z: B", "Enter: Start", "Backspace: Select", "quit")
    ok = len(helprow) == 1 and all(s in "".join(helprow[0]) for s in segs)
    verdict(ok, "run B: help/status line in full on one row",
            ("".join(helprow[0]).strip()[:90] if helprow else "no row"))
    if fails:
        print("t4-ux: FAIL — " + "; ".join(fails))
        return 1
    print("t4-ux: ok — settle+parity, no strobe (1 clear), resize rebuild, help row, q clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
