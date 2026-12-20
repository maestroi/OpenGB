#!/usr/bin/env python3
"""t1_ux.py — the T1 re-check item's own check (PLAN.md): a tester follows the
report's steps on the real binary, from a fresh start, at the reporter's sizes:
launch Libbet, watch the copyright screen from the FIRST drawn frame without
touching it, press the documented keys one at a time with pauses (the picture
must react), and quit clean (q -> exit 0, terminal restored). The terminal
picture must equal the headless picture exactly (first frame and settled, via
an independent PIL readback of a fresh --screenshot of the same frame count,
resampled by the documented integer-scale rule). exit 0 = every step passes.
"""
import os
import subprocess
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import t1_repro_sizes as R  # raw-pty VT rebuild machinery (same checks dir)

ROOT = Path(__file__).resolve().parent.parent
REPORT = []
KEYS = [(b"\x1b[C", "Right arrow"), (b"x", "X (A)"), (b"\x1b[C", "Right arrow"), (b"\r", "Enter (Start)")]


def say(msg):
    print(msg)
    REPORT.append(msg)


def write_report():
    evid = Path(os.environ.get("T1_UX_EVID", str(ROOT / ".git" / "openloop-evidence")))
    evid.mkdir(parents=True, exist_ok=True)
    (evid / "t1_ux.txt").write_text("\n".join(REPORT) + "\n")


def fail(msg):
    msg = "t1-ux: FAIL — " + msg
    print(msg)
    REPORT.append(msg)
    write_report()
    sys.exit(1)


def run_size(binp, rom, cols, rows, evid):
    pw, pr, _ = R.layout(cols, rows)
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

    def wait(pred, timeout, why):
        t0 = time.time()
        while time.time() - t0 < timeout:
            with lock:
                if pred(bytes(buf)):
                    return
            time.sleep(0.05)
        fail("%s: %s" % (tag, why))

    screen = R.VtScreen(cols, rows)
    fed = 0

    def feed_all():
        nonlocal fed
        with lock:
            data = bytes(buf[fed:])
        fed += screen.feed(data)
        return screen.image()

    try:
        # 1. Launch: the status line (title + keys) appears.
        wait(lambda b: b"LIBBET" in b, 30, "no status line (LIBBET) within 30s")
        # 2. Watch the copyright screen from the first drawn frame, untouched:
        #    settle on two identical non-blank rebuilds 0.7 s apart.
        prev, verdict = None, None
        t0 = time.time()
        while time.time() - t0 < 40 and verdict is None:
            time.sleep(0.7)
            img = feed_all()
            if prev == img and not R.blank(img):
                verdict = img
            prev = img
        if verdict is None:
            fail("%s: the copyright screen never settled within 40s" % tag)
        if screen.first_frame is None:
            fail("%s: no first drawn frame seen" % tag)
        frames = screen.homes
        # 3. Terminal == headless, first frame and settled, same frame counts.
        first_ref = evid / ("t1_ux.first.%s.png" % cols)
        full_ref = evid / ("t1_ux.full.%s.png" % cols)
        R.headless_ref(binp, rom, 1, first_ref)
        R.headless_ref(binp, rom, frames, full_ref)
        from PIL import Image

        f1 = Image.open(first_ref).convert("RGB").tobytes()
        fN = Image.open(full_ref).convert("RGB").tobytes()
        for name, got, want in (
            ("first", screen.first_frame, R.downscale(f1, pw, pr * 2)),
            ("settled", verdict, R.downscale(fN, pw, pr * 2)),
        ):
            if got != want:
                n = sum(
                    1
                    for p in range(pw * pr * 2)
                    if got[p * 3 : p * 3 + 3] != want[p * 3 : p * 3 + 3]
                )
                fail("%s %s frame: %d px differ vs headless" % (tag, name, n))
        say("%s: first frame and settled picture identical to headless (%d frames)" % (tag, frames))
        # 4. Keys one at a time with pauses; the picture must react to Enter.
        before = feed_all()
        for data, name in KEYS:
            with lock:
                child.stdin.write(data)
                child.stdin.flush()
            time.sleep(0.4)
            feed_all()
            say("%s: pressed %s" % (tag, name))
        changed = False
        t0 = time.time()
        while time.time() - t0 < 12 and not changed:
            time.sleep(0.3)
            img = feed_all()
            if img != before and not R.blank(img):
                changed = True
        if not changed:
            fail("%s: the picture did not change after the keys (Enter/Start)" % tag)
        say("%s: the picture changed after the keys" % tag)
        # 5. Clean exit on q; then no flicker: exactly one clear-screen (entry).
        with lock:
            child.stdin.write(b"q")
            child.stdin.flush()
        t0 = time.time()
        while child.poll() is None and time.time() - t0 < 10:
            time.sleep(0.1)
        if child.poll() is None:
            child.kill()
            fail("%s: q did not quit within 10s" % tag)
        if child.returncode != 0:
            fail("%s: q exited with rc %d, not 0" % (tag, child.returncode))
        time.sleep(0.3)
        with lock:
            whole = bytes(buf)
        feed_all()
        if whole.count(b"\x1b[2J") != 1:
            fail("%s: %d clear-screens (flicker; expected 1 on entry)" % (tag, whole.count(b"\x1b[2J")))
        if b"\x1b[?1049l" not in whole:
            fail("%s: no alternate-screen exit — terminal not restored" % tag)
        say("%s: q quit clean (rc 0), terminal restored, one clear-screen total" % tag)
    finally:
        if child.poll() is None:
            child.kill()
        child.wait()


def main():
    rom = os.environ.get("T1_ROM", str(ROOT / "roms" / "libbet.gb"))
    if not Path(rom).is_file():
        fail("ROM not found: %s" % rom)
    subprocess.run(["cargo", "build", "-q", "-p", "gb-cli"], cwd=ROOT, check=True)
    binp = str(ROOT / "target" / "debug" / "gb-cli")
    evid = Path(os.environ.get("T1_UX_EVID", str(ROOT / ".git" / "openloop-evidence")))
    evid.mkdir(parents=True, exist_ok=True)
    for cols, rows in R.SIZES:
        run_size(binp, rom, cols, rows, evid)
    say("t1-ux: ok — launch, first frame, keys with pauses, clean exit, terminal==headless at all %d reporter sizes" % len(R.SIZES))
    write_report()
    sys.exit(0)


if __name__ == "__main__":
    main()
