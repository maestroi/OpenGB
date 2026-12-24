#!/usr/bin/env python3
"""t1_repro.py — the T1 reproduction as a runnable check (exit 0 = pass).

Drives the real opengb on a raw 160x80 pty the way the reporter did — one key
at a time with pauses: wait the status line, watch the copyright screen settle
— parses the raw VT stream in true VT order (SGR before glyph, CUP tracked via
\\x1b[H homes), rebuilds the 160x144 shade image, and compares it against a
headless --screenshot reference of the same frame count with checks/png.py cmp
(exact values, independent reader; the reference is the headless path, never
our own capture). Then Enter into the floor: the picture must change (the key
reached the game).

Negative control: T1_REPRO_REF=<png> judges against that reference instead of
regenerating one (seen red on a deliberately corrupted reference).
Env: T1_ROM (default roms/libbet.gb).
"""
import os
import subprocess
import sys
import threading
import time
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
REPORT = []
COLS, ROWS, PICTURE_ROWS = 160, 80, 72
SHADES = [(255, 255, 255), (170, 170, 170), (85, 85, 85), (0, 0, 0)]
WHITE = (255, 255, 255)
BLACK = (0, 0, 0)


def snap(rgb):
    return min(SHADES, key=lambda s: sum((a - b) ** 2 for a, b in zip(rgb, s)))


class VtScreen:
    """160x80 cell grid fed with the raw byte stream in true VT order."""

    def __init__(self):
        self.grid = [[None] * COLS for _ in range(ROWS)]
        self.row = self.col = 0
        self.fg = self.bg = WHITE
        self.homes = 0

    def feed(self, data):
        """Feed bytes; return the offset where parsing stopped (a trailing
        escape sequence may be cut by the snapshot — keep it for next time)."""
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
                i += 2  # two-byte escape, not used by the stream
            elif b == 0x0D:
                self.col = 0
                i += 1
            elif b == 0x0A:
                self.row = (self.row + 1) % ROWS
                i += 1
            else:
                ch, n = utf8_at(data, i)
                if self.col < COLS:
                    self.grid[self.row][self.col] = (ch, self.fg, self.bg)
                    self.col += 1
                i += n
        return len(data)

    def csi(self, seq):
        if seq == b"\x1b[H":
            self.row = self.col = 0
            self.homes += 1
        elif seq == b"\x1b[2J":
            for row in self.grid:
                row[:] = [None] * COLS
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
        """160x144 RGB: terminal row y paints GB rows 2y (top) / 2y+1 (bot);
        an unlit cell paints the current bg, a lit half paints fg over bg."""
        out = bytearray()
        for row in self.grid[:PICTURE_ROWS]:
            tops, bots = bytearray(), bytearray()
            for ch, fg, bg in (c if c is not None else (" ", WHITE, WHITE) for c in row):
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


def write_report(evid):
    evid.mkdir(parents=True, exist_ok=True)
    (evid / "t1_repro.txt").write_text("\n".join(REPORT) + "\n")


def fail(msg):
    msg = "t1-repro: FAIL — " + msg
    print(msg)
    REPORT.append(msg)
    try:
        write_report(Path(os.environ.get("T1_EVID", "/tmp")))
    except OSError:
        pass
    sys.exit(1)


def main():
    rom = os.environ.get("T1_ROM", str(ROOT / "roms" / "libbet.gb"))
    if not Path(rom).is_file():
        fail("ROM not found: %s" % rom)
    subprocess.run(["cargo", "build", "-q", "-p", "opengb"], cwd=ROOT, check=True)
    binp = str(ROOT / "target" / "debug" / "opengb")

    git_dir = (
        subprocess.run(
            ["git", "rev-parse", "--git-dir"], cwd=ROOT, capture_output=True
        )
        .stdout.decode()
        .strip()
    )
    evid = Path(git_dir if os.path.isabs(git_dir) else ROOT / git_dir) / "openloop-evidence"
    evid.mkdir(parents=True, exist_ok=True)
    os.environ["T1_EVID"] = str(evid)

    # A raw pty at 160x80 (script(1) + stty), the game started under it.
    cmd = "stty rows 80 cols 160; exec '%s' '%s'" % (binp, rom)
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
        with lock:
            if pred(bytes(buf)):
                return
        fail(why)

    try:
        # The reporter's first pause: the status line (it carries the cart title).
        wait(lambda b: b"LIBBET" in b, 30, "no status line (LIBBET) within 30s")

        # Second pause: watch the copyright screen settle (two identical,
        # non-blank rebuilds 0.7 s apart) before judging it.
        screen = VtScreen()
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
            fail("the screen never settled on a picture within 40s")
        frames = screen.homes  # one \x1b[H per redrawn frame
        if frames == 0:
            fail("no frame redraws (\\x1b[H) seen")
        say("t1-repro: settled on the copyright screen at %d frames" % frames)

        # The headless reference of the same frame count — never our own
        # capture. T1_REPRO_REF overrides it for the negative control.
        ours_path = evid / "t1_repro.png"
        Image.frombytes("RGB", (COLS, 144), verdict).save(ours_path)
        ref_override = os.environ.get("T1_REPRO_REF")
        if ref_override:
            ref_path = Path(ref_override)
            if not ref_path.is_file():
                fail("T1_REPRO_REF not found: %s" % ref_path)
        else:
            ref_path = evid / "t1_repro.ref.png"
            st = subprocess.run(
                [
                    binp,
                    "--headless",
                    "--frames",
                    str(frames),
                    "--screenshot",
                    str(ref_path),
                    rom,
                ]
            )
            if st.returncode != 0:
                fail("the headless reference run failed (rc %d)" % st.returncode)

        cmp = subprocess.run(
            ["python3", str(ROOT / "checks" / "png.py"), "cmp", str(ours_path), str(ref_path)],
            capture_output=True,
        )
        cmp_out = cmp.stdout.decode().strip()
        say("png.py cmp: %s (rc %d)" % (cmp_out, cmp.returncode))
        if cmp.returncode != 0 or cmp_out != "identical":
            # First divergent cell + the symptom's direction, for the trace.
            a = Image.open(ours_path).convert("RGB").getdata()
            b = Image.open(ref_path).convert("RGB").getdata()
            first = None
            b_over_w = w_over_b = 0
            for p, (o, r) in enumerate(zip(a, b)):
                if o != r:
                    if o == BLACK and r == WHITE:
                        b_over_w += 1
                    elif o == WHITE and r == BLACK:
                        w_over_b += 1
                    if first is None:
                        first = (p // COLS, p % COLS, o, r)
            where = (
                "row %d col %d: terminal #%02X%02X%02X vs headless #%02X%02X%02X"
                % (first[0], first[1], *first[2], *first[3])
                if first
                else "none"
            )
            fail(
                "the terminal picture departs from the headless picture — T1 "
                "reproduced: %s; first divergent cell: %s; black-over-white px: "
                "%d; white-over-black px: %d" % (cmp_out, where, b_over_w, w_over_b)
            )

        # The reporter's next step: Enter into the floor, one key at a time.
        # Start is processed on a game frame, so poll: the picture must change
        # within 15 s — the key reached the game.
        child.stdin.write(b"\r")
        child.stdin.flush()
        play = VtScreen()
        fed2 = len(buf)
        changed = False
        t1 = time.time()
        while time.time() - t1 < 15 and not changed:
            time.sleep(0.5)
            snap, pos = snapshot(fed2)
            fed2 = pos + play.feed(snap)
            changed = play.image() != verdict
        if not changed:
            fail("Enter never changed the picture within 15 s — the key never reached the game")
        say("t1-repro: Enter reached the floor (picture changed)")
    finally:
        try_kill()
        child.wait()
    say("t1-repro: ok")
    write_report(evid)
    sys.exit(0)


if __name__ == "__main__":
    main()
