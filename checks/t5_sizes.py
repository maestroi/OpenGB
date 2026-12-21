#!/usr/bin/env python3
"""t5_sizes.py — the permanent lock at the reporter's size 173x56 (T5 ratchet).

The T5 ticket's repro (raw pty, nothing answering the probes -> the reported
half-block path) is proven correct on this tree at 173x56 (NOTES [t5] 1219,
wiki Terminal Graphics), so the premise-false ruling rewrote the item to a
green ratchet: this check locks that size forever. It reuses the proven
checks/t1_repro_sizes.py parser (VtScreen/downscale/layout — never a new
scratch parser): raw pty at 173x56, wait the status line, let the title
settle, rebuild the raw VT stream in true VT order, compare the first drawn
frame AND the settled picture exactly against a fresh headless --screenshot
of the same frame count downscaled by the integer-scale rule (uniform s*s
blocks, darkest per channel, exact RGB, independent reader: PIL readback —
never our own capture). Asserts the 160:72 shape at a whole scale, no
unpainted cells inside the picture, no clipping, a readable black-on-white
status row. Negative control: T5_SIZES_BAD=1 flips white<->black in the
references — the check must go red. Env: T5_ROM.
"""
import os
import subprocess
import sys
import threading
import time
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "checks"))
import t1_repro_sizes as t1  # the proven parser — never a new scratch parser

COLS, ROWS = 173, 56
SHAPES = ((160, 72), (80, 36), (40, 18), (20, 9))  # 160:72 at s in {1,2,4,8}
REPORT = []
SNAP = {}


def say(msg):
    print(msg)
    REPORT.append(msg)


def write_report():
    evid = Path(SNAP["dir"])
    evid.mkdir(parents=True, exist_ok=True)
    (evid / "t5_sizes.txt").write_text("\n".join(REPORT) + "\n")


def fail(msg):
    msg = "t5-sizes: FAIL — " + msg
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


def compare(name, got, want, pw, ph):
    """Exact RGB compare; on mismatch name the first divergent pixel."""
    if len(got) != len(want):
        fail(
            "%s frame: length mismatch (terminal %d bytes vs headless %d)"
            % (name, len(got), len(want))
        )
    n = 0
    first = None
    for p in range(pw * ph):
        if got[p * 3 : p * 3 + 3] != want[p * 3 : p * 3 + 3]:
            n += 1
            if first is None:
                first = (
                    p // pw,
                    p % pw,
                    got[p * 3 : p * 3 + 3],
                    want[p * 3 : p * 3 + 3],
                )
    if first is None:
        return
    fail(
        "%s frame: %d px differ; first divergent cell: row %d col %d: "
        "terminal #%02X%02X%02X vs headless #%02X%02X%02X"
        % (name, n, first[0], first[1], *first[2], *first[3])
    )


def run(binp, rom, evid):
    tag = "%dx%d" % (COLS, ROWS)
    pw, pr, off_x = t1.layout(COLS, ROWS)
    cmd = "stty rows %d cols %d; exec '%s' '%s'" % (ROWS, COLS, binp, rom)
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

        # Second pause: watch the title settle (two identical, non-blank
        # rebuilds 0.7 s apart) before judging it.
        screen = t1.VtScreen(COLS, ROWS)
        fed = 0
        prev = None
        verdict = None
        t0 = time.time()
        while time.time() - t0 < 40 and verdict is None:
            time.sleep(0.7)
            snap, pos = snapshot(fed)
            fed = pos + screen.feed(snap)
            img = screen.image()
            if prev == img and not t1.blank(img):
                verdict = img
            prev = img
        if verdict is None:
            fail("%s: the screen never settled on a picture within 40s" % tag)
        if screen.first_frame is None:
            fail("%s: no second frame redraw (\\x1b[H) — no first frame seen" % tag)
        frames = screen.homes

        # Geometry: the 160:72 shape at a whole scale, centred, nothing
        # clipped, every cell inside the picture painted.
        if (pw, pr) not in SHAPES:
            fail(
                "%s: picture %dx%d cells is not the 160:72 shape at a whole "
                "scale in {1,2,4,8}" % (tag, pw, pr)
            )
        if off_x + pw > COLS or pr + 1 > ROWS:
            fail(
                "%s: picture clipped (off_x=%d pw=%d cols=%d; pr=%d rows=%d)"
                % (tag, off_x, pw, COLS, pr, ROWS)
            )
        painted = sum(
            1
            for row in screen.grid[:pr]
            for cell in row[off_x : off_x + pw]
            if cell is not None
        )
        if painted != pw * pr:
            fail("%s: unpainted cells inside the picture (%d/%d)" % (tag, painted, pw * pr))
        # The status row sits directly under the picture: readable text on an
        # explicit black-on-white (term.rs's T1-garble fix).
        status_cells = screen.grid[pr]
        status = "".join(
            ch.replace("\u00a0", " ") for ch, _, _ in (c for c in status_cells if c)
        )
        if not (
            "LIBBET" in status
            and "arrows: d-pad" in status
            and "Enter: Start" in status
            and "Esc/q: quit" in status
        ):
            fail("%s: status row not readable: %r" % (tag, status.strip()))
        for cell in status_cells:
            if cell is not None and (cell[1] != (0, 0, 0) or cell[2] != (255, 255, 255)):
                fail(
                    "%s: status row not black-on-white (fg #%02X%02X%02X bg #%02X%02X%02X)"
                    % (tag, *cell[1], *cell[2])
                )
        say(
            "%s: settled at %d frames; first frame captured; geometry s=%d "
            "pic=%dx%d off_x=%d painted=%d/%d bounds=True centred=True "
            "shape160:72=True; status row: %r"
            % (tag, frames, 160 // pw, pw, pr, off_x, painted, pw * pr, status.strip())
        )

        # Exact compares against headless references of the same frame counts
        # — never our own capture — downscaled by the integer-scale rule.
        first_ref = evid / "t5_sizes.first.png"
        full_ref = evid / "t5_sizes.full.png"
        headless_ref(binp, rom, 1, first_ref)
        headless_ref(binp, rom, frames, full_ref)
        f1 = Image.open(first_ref).convert("RGB").tobytes()
        fN = Image.open(full_ref).convert("RGB").tobytes()
        want1 = t1.downscale(f1, pw, pr * 2)
        wantN = t1.downscale(fN, pw, pr * 2)
        if os.environ.get("T5_SIZES_BAD"):
            # Negative control (QA): flip white<->black in the references —
            # the check must go red, with the first divergent cell named.
            flip = lambda b: bytes({0: 255, 255: 0}.get(x, x) for x in b)
            want1, wantN = flip(want1), flip(wantN)
        Image.frombytes("RGB", (pw, pr * 2), verdict).save(evid / "t5_sizes.png")
        Image.frombytes("RGB", (pw, pr * 2), wantN).save(evid / "t5_sizes.ref.png")
        compare("first", screen.first_frame, want1, pw, pr * 2)
        compare("settled", verdict, wantN, pw, pr * 2)
        say("%s: first frame and settled picture identical to the headless reference" % tag)
    finally:
        try_kill()
        child.wait()


def main():
    rom = os.environ.get("T5_ROM", str(ROOT / "roms" / "libbet.gb"))
    if not Path(rom).is_file():
        fail("ROM not found: %s" % rom)
    subprocess.run(["cargo", "build", "-q", "-p", "opengb"], cwd=ROOT, check=True)
    binp = str(ROOT / "target" / "debug" / "opengb")
    git_dir = (
        subprocess.run(["git", "rev-parse", "--git-dir"], cwd=ROOT, capture_output=True)
        .stdout.decode()
        .strip()
    )
    evid = Path(git_dir if os.path.isabs(git_dir) else ROOT / git_dir) / "openloop-evidence"
    evid.mkdir(parents=True, exist_ok=True)
    SNAP["dir"] = str(evid)
    run(binp, rom, evid)
    say("t5-sizes: ok — 173x56 matches its headless reference (shape, painted, status)")
    write_report()
    sys.exit(0)


if __name__ == "__main__":
    main()
