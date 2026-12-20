#!/usr/bin/env python3
"""t1_repro_sizes.py — the reporter's reopened picture fault, reproduced at
the sizes they tried (exit 0 = pass, every size).

Drives the real gb-cli on raw ptys at 160x80, 180x80, 250x110 and 100x40 the
way the reporter did — one key at a time with pauses: wait the status line,
watch the copyright screen settle — parses each raw stream in true VT order
(SGR before glyph, \\x1b[H homes, \\x1b[2J clears), rebuilds the terminal
picture, and compares it exactly, through an independent reader (PIL), against
a headless --screenshot of the same frame count resampled by the documented
scale-to-fit rule (every output pixel the darkest of its source block; 1:1 at
160x80). The FIRST drawn frame — before any resize — is compared too, and the
first divergent cell plus the red trace are recorded. Env: T1_ROM.
"""
import os
import subprocess
import sys
import threading
import time
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SIZES = [(160, 80), (180, 80), (250, 110), (100, 40)]
REPORT = []
SNAP = {}  # evid dir, set in main()


def snap(rgb):
    return min(
        [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)],
        key=lambda s: sum((a - b) ** 2 for a, b in zip(rgb, s)),
    )


def layout(cols, rows):
    """The integer-scale rule (term.rs layout, T2 reopen): the largest
    picture that fits at a whole-number scale s in {1,2,4,8} — each divides
    160 and 72 evenly, so every block is the same size; 1:1 at >=160x73,
    centred. Windows under 20x10 keep the clamped fractional fit."""
    if cols < 1 or rows < 2:
        return None
    avail = rows - 1
    for s in (1, 2, 4, 8):
        pw, pr = 160 // s, 72 // s
        if pw <= cols and pr <= avail:
            return pw, pr, (cols - pw) // 2
    num, den = (cols, 160) if cols * 72 <= avail * 160 else (avail, 72)
    pw = max(1, 160 * num // den)
    pr = max(1, 72 * num // den)
    return pw, pr, (cols - pw) // 2


def downscale(px, pw, ph):
    """term.rs scale(): every output pixel the darkest of its source block."""
    out = bytearray()
    for y in range(ph):
        y0 = min(y * 144 // ph, 143)
        y1 = min(max(-(-((y + 1) * 144) // ph), y0 + 1), 144)
        for x in range(pw):
            x0 = min(x * 160 // pw, 159)
            x1 = min(max(-(-((x + 1) * 160) // pw), x0 + 1), 160)
            m = [255, 255, 255]
            for yy in range(y0, y1):
                for xx in range(x0, x1):
                    i = (yy * 160 + xx) * 3
                    m[0] = min(m[0], px[i])
                    m[1] = min(m[1], px[i + 1])
                    m[2] = min(m[2], px[i + 2])
            out += bytes(m)
    return bytes(out)


class VtScreen:
    """cols x rows cell grid fed with the raw byte stream in true VT order."""

    def __init__(self, cols, rows):
        self.cols, self.rows = cols, rows
        self.pw, self.pr, self.off_x = layout(cols, rows)
        self.grid = [[None] * cols for _ in range(rows)]
        self.row = self.col = 0
        self.fg = self.bg = (255, 255, 255)
        self.homes = 0
        self.first_frame = None  # grid at the 2nd home = the 1st drawn frame

    def feed(self, data):
        i = 0
        while i < len(data):
            b = data[i]
            if b == 0x1B and i + 1 < len(data) and data[i + 1] == 0x5B:
                k = i + 2
                while k < len(data) and not (0x40 <= data[k] <= 0x7E):
                    k += 1
                if k >= len(data):
                    return i  # cut mid-sequence: resume here next time
                self.csi(data[i : k + 1])
                i = k + 1
            elif b == 0x1B:
                if i + 2 > len(data):
                    return i
                i += 2
            elif b == 0x0D:
                self.col = 0
                i += 1
            elif b == 0x0A:
                self.row = (self.row + 1) % self.rows
                i += 1
            else:
                ch, n = utf8_at(data, i)
                if self.col < self.cols:
                    self.grid[self.row][self.col] = (ch, self.fg, self.bg)
                    self.col += 1
                i += n
        return len(data)

    def csi(self, seq):
        if seq == b"\x1b[H":
            if self.homes == 1 and self.first_frame is None:
                self.first_frame = self.image()  # frame 1, complete
            self.row = self.col = 0
            self.homes += 1
        elif seq == b"\x1b[2J":
            for row in self.grid:
                row[:] = [None] * self.cols
        elif seq.endswith(b"m") and len(seq) > 2:
            params = seq[2:-1].split(b";")
            j = 0
            while j < len(params):
                if (
                    params[j] in (b"38", b"48")
                    and j + 5 <= len(params)
                    and params[j + 1] == b"2"
                ):
                    rgb = tuple(int(p) for p in params[j + 2 : j + 5])
                    if params[j] == b"38":
                        self.fg = rgb
                    else:
                        self.bg = rgb
                    j += 5
                else:
                    j += 1

    def image(self):
        """pw x 2*pr RGB: cell row y paints GB rows 2y/2y+1; an unlit cell
        paints the current bg, a lit half paints fg over bg."""
        out = bytearray()
        for row in self.grid[: self.pr]:
            tops, bots = bytearray(), bytearray()
            cells = row[self.off_x : self.off_x + self.pw]
            for ch, fg, bg in (c if c is not None else (" ", (255, 255, 255), (255, 255, 255)) for c in cells):
                if ch in (" ", "\u00a0"):
                    top = bot = bg
                elif ch == "\u2580":
                    top, bot = fg, bg
                elif ch == "\u2584":
                    top, bot = bg, fg
                else:
                    top = bot = fg
                tops += bytes(snap(top))
                bots += bytes(snap(bot))
            out += tops + bots
        return bytes(out)


def utf8_at(data, i):
    if data[i] < 0x80:
        return chr(data[i]), 1
    for ln in (4, 3, 2):
        try:
            s = data[i : i + ln].decode("utf-8")
        except UnicodeDecodeError:
            continue
        c = s[0]
        return c, len(c.encode("utf-8"))
    return "?", 1


def blank(img):
    return len(set(img[i : i + 3] for i in range(0, len(img), 3))) <= 1


def say(msg):
    print(msg)
    REPORT.append(msg)


def write_report():
    evid = Path(SNAP["dir"])
    evid.mkdir(parents=True, exist_ok=True)
    (evid / "t1_repro_sizes.txt").write_text("\n".join(REPORT) + "\n")


def fail(msg):
    msg = "t1-repro-sizes: FAIL — " + msg
    print(msg)
    REPORT.append(msg)
    write_report()
    sys.exit(1)


def headless_ref(binp, rom, frames, path):
    st = subprocess.run(
        [binp, "--headless", "--frames", str(frames), "--screenshot", str(path), rom]
    )
    if st.returncode != 0:
        fail("the headless reference run failed (rc %d)" % st.returncode)


def run_size(binp, rom, cols, rows, evid):
    pw, pr, _ = layout(cols, rows)
    tag = "%dx%d" % (cols, rows)
    cmd = "stty rows %d cols %d; exec '%s' '%s'" % (rows, cols, binp, rom)
    child = subprocess.Popen(
        ["script", "-qefc", cmd, "/dev/null"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    buf = bytearray()
    lock = threading.Lock()

    def pump():
        for chunk in iter(lambda: child.stdout.read(1 << 16), b""):
            with lock:
                buf.extend(chunk)

    threading.Thread(target=pump, daemon=True).start()

    def try_kill():
        try:
            child.stdin.write(b"\x1b")
            child.stdin.flush()
        except (OSError, ValueError):
            pass
        for _ in range(20):
            if child.poll() is not None:
                return
            time.sleep(0.05)
        child.kill()

    def snapshot(fed):
        with lock:
            snap = bytes(buf[fed : len(buf)])
        return snap, fed

    def wait(pred, timeout, why):
        t0 = time.time()
        while time.time() - t0 < timeout:
            with lock:
                if pred(bytes(buf)):
                    return
            time.sleep(0.05)
        fail("%s: %s" % (tag, why))

    try:
        # The reporter's first pause: the status line (it carries the title).
        wait(lambda b: b"LIBBET" in b, 30, "no status line (LIBBET) within 30s")

        # Second pause: watch the copyright screen settle (two identical,
        # non-blank rebuilds 0.7 s apart) before judging it.
        screen = VtScreen(cols, rows)
        fed = 0
        prev = None
        verdict = None
        t0 = time.time()
        while time.time() - t0 < 40 and verdict is None:
            time.sleep(0.7)
            snap, pos = snapshot(fed)
            fed = pos + screen.feed(snap)
            img = screen.image()
            if prev == img and not blank(img):
                verdict = img
            prev = img
        if verdict is None:
            fail("%s: the screen never settled on a picture within 40s" % tag)
        if screen.first_frame is None:
            fail("%s: no second frame redraw (\\x1b[H) — no first frame seen" % tag)
        frames = screen.homes
        say("%s: settled at %d frames; first frame captured" % (tag, frames))

        # Exact compares against headless references of the same frame counts
        # — never our own capture — resampled by the documented rule.
        first_ref = evid / ("t1_repro_sizes.first.%s.png" % cols)
        full_ref = evid / ("t1_repro_sizes.full.%s.png" % cols)
        headless_ref(binp, rom, 1, first_ref)
        headless_ref(binp, rom, frames, full_ref)
        f1 = Image.open(first_ref).convert("RGB").tobytes()
        fN = Image.open(full_ref).convert("RGB").tobytes()
        want1 = downscale(f1, pw, pr * 2)
        wantN = downscale(fN, pw, pr * 2)
        if os.environ.get("T1_REPRO_SIZES_BAD"):
            # Negative control (QA): flip white<->black in the references —
            # the check must go red, with the first divergent cell named.
            flip = lambda b: bytes(
                {0: 255, 255: 0}.get(x, x) for x in b
            )
            want1, wantN = flip(want1), flip(wantN)
        ours = evid / ("t1_repro_sizes.%s.png" % cols)
        refp = evid / ("t1_repro_sizes.%s.ref.png" % cols)
        Image.frombytes("RGB", (pw, pr * 2), verdict).save(ours)
        Image.frombytes("RGB", (pw, pr * 2), wantN).save(refp)
        for name, got, want in (("first", screen.first_frame, want1), ("settled", verdict, wantN)):
            if got != want:
                first = None
                n = 0
                for p in range(pw * pr * 2):
                    if got[p * 3 : p * 3 + 3] != want[p * 3 : p * 3 + 3]:
                        n += 1
                        if first is None:
                            first = (p // pw, p % pw, got[p * 3 : p * 3 + 3], want[p * 3 : p * 3 + 3])
                if first is None:
                    fail(
                        "%s %s frame: length mismatch (terminal %d bytes vs headless %d)"
                        % (tag, name, len(got), len(want))
                    )
                fail(
                    "%s %s frame: %d px differ; first divergent cell: row %d col %d: "
                    "terminal #%02X%02X%02X vs headless #%02X%02X%02X"
                    % (
                        tag,
                        name,
                        n,
                        first[0],
                        first[1],
                        *first[2],
                        *first[3],
                    )
                )
        say("%s: first frame and settled picture identical to the headless reference" % tag)
    finally:
        try_kill()
        child.wait()


def main():
    rom = os.environ.get("T1_ROM", str(ROOT / "roms" / "libbet.gb"))
    if not Path(rom).is_file():
        fail("ROM not found: %s" % rom)
    subprocess.run(["cargo", "build", "-q", "-p", "gb-cli"], cwd=ROOT, check=True)
    binp = str(ROOT / "target" / "debug" / "gb-cli")
    git_dir = (
        subprocess.run(["git", "rev-parse", "--git-dir"], cwd=ROOT, capture_output=True)
        .stdout.decode()
        .strip()
    )
    evid = Path(git_dir if os.path.isabs(git_dir) else ROOT / git_dir) / "openloop-evidence"
    evid.mkdir(parents=True, exist_ok=True)
    SNAP["dir"] = str(evid)
    for cols, rows in SIZES:
        run_size(binp, rom, cols, rows, evid)
    say("t1-repro-sizes: ok — all %d sizes match their headless references" % len(SIZES))
    write_report()
    sys.exit(0)


if __name__ == "__main__":
    main()
