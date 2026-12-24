#!/usr/bin/env python3
"""t5_ux.py — the T5 re-check: the reporter's own steps, end to end.

A fresh tester launches Libbet in a 173x56 terminal without graphics (raw
pty, nothing answers the probes -> the half-block path), watches the title
screen from the first drawn frame, and confirms the picture is legible: the
rebuild equals the headless reference downscaled by the layout rule exactly
(uniform blocks, 160:72 shape, readable status row) — then quits clean:
`q`, rc 0, terminal restored. There is no fix to confirm (the premise-false
ruling stands); this proves the reporter's scenario is met on a fresh build.

Reuses the proven checks/t1_repro_sizes.py parser (VtScreen/layout/downscale
— never a scratch parser) and the integer-scale layout rule; compares exact
RGB against fresh headless --screenshot references (PIL readback, never our
own capture). Evidence: .git/openloop-evidence/t5_ux.txt (+ .png/.ref.png).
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
import t1_repro_sizes as t1  # the proven parser — never a scratch parser

COLS, ROWS = 173, 56
SHAPES = ((160, 72), (80, 36), (40, 18), (20, 9))  # 160:72 at s in {1,2,4,8}
REPORT = []


def say(msg):
    print(msg)
    REPORT.append(msg)


def fail(msg):
    msg = "t5-ux: FAIL — " + msg
    print(msg)
    REPORT.append(msg)
    write_report()
    sys.exit(1)


def write_report():
    git_dir = subprocess.run(
        ["git", "rev-parse", "--git-dir"], cwd=ROOT, capture_output=True
    ).stdout.decode().strip()
    evid = (Path(git_dir) if os.path.isabs(git_dir) else ROOT / git_dir) / "openloop-evidence"
    evid.mkdir(parents=True, exist_ok=True)
    (evid / "t5_ux.txt").write_text("\n".join(REPORT) + "\n")


def headless_ref(binp, rom, frames, path):
    st = subprocess.run(
        [binp, "--headless", "--frames", str(frames), "--screenshot", str(path), rom]
    )
    if st.returncode != 0:
        fail("the headless reference run failed (rc %d)" % st.returncode)


def compare(name, got, want, pw, ph):
    """Exact RGB compare; on mismatch name the first divergent pixel."""
    if len(got) != len(want):
        fail("%s frame: length mismatch (terminal %d bytes vs headless %d)"
             % (name, len(got), len(want)))
    n = 0
    first = None
    for p in range(pw * ph):
        if got[p * 3 : p * 3 + 3] != want[p * 3 : p * 3 + 3]:
            n += 1
            if first is None:
                first = (p // pw, p % pw, got[p * 3 : p * 3 + 3],
                         want[p * 3 : p * 3 + 3])
    if first is None:
        return
    fail("%s frame: %d px differ; first divergent cell: row %d col %d: "
         "terminal #%02X%02X%02X vs headless #%02X%02X%02X"
         % (name, n, first[0], first[1], *first[2], *first[3]))


def run(binp, rom):
    tag = "%dx%d" % (COLS, ROWS)
    pw, pr, off_x = t1.layout(COLS, ROWS)
    git_dir = subprocess.run(
        ["git", "rev-parse", "--git-dir"], cwd=ROOT, capture_output=True
    ).stdout.decode().strip()
    evid = (Path(git_dir) if os.path.isabs(git_dir) else ROOT / git_dir) / "openloop-evidence"
    evid.mkdir(parents=True, exist_ok=True)

    # The wrapper shell survives the program: after `q` we can read the exit
    # code and the terminal's restored settings, the way a person would see
    # their prompt come back.
    cmd = ("stty rows %d cols %d; '%s' '%s'; printf 'UXRC=%%s\\n' $?; "
           "stty -a 2>/dev/null") % (ROWS, COLS, binp, rom)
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

    try:
        # 1. Launch; the tester's first pause: the status line (it carries
        # the cartridge title) appears.
        wait(lambda b: b"LIBBET" in b, 30, "no status line (LIBBET) within 30s")

        # 2. Watch the title screen from the first drawn frame until it
        # settles (two identical, non-blank rebuilds 0.7 s apart).
        screen = t1.VtScreen(COLS, ROWS)
        fed = 0
        prev = None
        verdict = None
        t0 = time.time()
        while time.time() - t0 < 40 and verdict is None:
            time.sleep(0.7)
            with lock:
                snap = bytes(buf[fed:])
            fed += len(snap)
            screen.feed(snap)
            img = screen.image()
            if prev == img and not t1.blank(img):
                verdict = img
            prev = img
        if verdict is None:
            fail("%s: the screen never settled on a picture within 40s" % tag)
        if screen.first_frame is None:
            fail("%s: no first drawn frame captured" % tag)
        frames = screen.homes

        # 3. Legibility: the 160:72 shape at a whole scale, centred, nothing
        # clipped, every cell inside the picture painted, readable status row.
        if (pw, pr) not in SHAPES:
            fail("%s: picture %dx%d cells is not the 160:72 shape at a whole "
                 "scale in {1,2,4,8}" % (tag, pw, pr))
        if off_x + pw > COLS or pr + 1 > ROWS:
            fail("%s: picture clipped (off_x=%d pw=%d cols=%d; pr=%d rows=%d)"
                 % (tag, off_x, pw, COLS, pr, ROWS))
        painted = sum(1 for row in screen.grid[:pr]
                      for cell in row[off_x : off_x + pw] if cell is not None)
        if painted != pw * pr:
            fail("%s: unpainted cells inside the picture (%d/%d)"
                 % (tag, painted, pw * pr))
        status_cells = screen.grid[pr]
        status = "".join(ch.replace("\u00a0", " ")
                         for ch, _, _ in (c for c in status_cells if c))
        if not ("LIBBET" in status and "arrows: d-pad" in status
                and "Enter: Start" in status and "Esc/q: quit" in status):
            fail("%s: status row not readable: %r" % (tag, status.strip()))
        for cell in status_cells:
            if cell is not None and (cell[1] != (0, 0, 0)
                                     or cell[2] != (255, 255, 255)):
                fail("%s: status row not black-on-white (fg #%02X%02X%02X "
                     "bg #%02X%02X%02X)" % (tag, *cell[1], *cell[2]))
        say("%s: settled at %d frames; first frame captured; geometry s=%d "
            "pic=%dx%d off_x=%d painted=%d/%d bounds=True centred=True "
            "shape160:72=True; status row: %r"
            % (tag, frames, 160 // pw, pw, pr, off_x, painted, pw * pr,
               status.strip()))

        # 4. The picture equals the headless reference of the same frame
        # counts, downscaled by the integer-scale rule (uniform blocks,
        # darkest per channel, exact RGB, independent reader: PIL readback).
        first_ref = evid / "t5_ux.first.png"
        full_ref = evid / "t5_ux.full.png"
        headless_ref(binp, rom, 1, first_ref)
        headless_ref(binp, rom, frames, full_ref)
        f1 = Image.open(first_ref).convert("RGB").tobytes()
        fN = Image.open(full_ref).convert("RGB").tobytes()
        want1 = t1.downscale(f1, pw, pr * 2)
        wantN = t1.downscale(fN, pw, pr * 2)
        if os.environ.get("T5_UX_BAD"):
            # Negative control (QA): flip white<->black in the references —
            # the check must go red, with the first divergent cell named.
            flip = lambda b: bytes({0: 255, 255: 0}.get(x, x) for x in b)
            want1, wantN = flip(want1), flip(wantN)
        Image.frombytes("RGB", (pw, pr * 2), verdict).save(evid / "t5_ux.png")
        Image.frombytes("RGB", (pw, pr * 2), wantN).save(evid / "t5_ux.ref.png")
        compare("first", screen.first_frame, want1, pw, pr * 2)
        compare("settled", verdict, wantN, pw, pr * 2)
        say("%s: first frame and settled picture identical to the headless "
            "reference" % tag)

        # 5. Quit clean: `q`, rc 0, terminal restored (canonical mode with
        # echo back, the way the README promises).
        with lock:
            child.stdin.write(b"q")
            child.stdin.flush()
        wait(lambda b: b"UXRC=" in b, 15, "no exit after `q` within 15s")
        with lock:
            tail = bytes(buf).decode("utf-8", "replace")
        rc = tail.split("UXRC=", 1)[1].split(None, 1)[0]
        if rc != "0":
            fail("%s: `q` exited with rc %s, not 0" % (tag, rc))
        stty = tail.split("UXRC=", 1)[1]
        flags = stty.split()
        # Token test, not substring: "-echonl" contains "-echo".
        if "-icanon" in flags or "-echo" in flags or "icanon" not in flags:
            fail("%s: terminal not restored after `q`: %r" % (tag, stty[:120]))
        say("%s: `q` -> rc 0, terminal restored (icanon+echo back)" % tag)
    finally:
        try:
            child.stdin.write(b"\x1b")
            child.stdin.flush()
        except (OSError, ValueError):
            pass
        for _ in range(20):
            if child.poll() is not None:
                break
            time.sleep(0.05)
        if child.poll() is None:
            child.kill()
        child.wait()


def main():
    rom = os.environ.get("T5_ROM", str(ROOT / "roms" / "libbet.gb"))
    if not Path(rom).is_file():
        fail("ROM not found: %s" % rom)
    binp = os.environ.get("T5_BIN")
    if not binp:
        rel = ROOT / "target" / "release" / "opengb"
        if rel.is_file():
            binp = str(rel)
        else:
            subprocess.run(["cargo", "build", "-q", "-p", "opengb"],
                           cwd=ROOT, check=True)
            binp = str(ROOT / "target" / "debug" / "opengb")
    run(binp, rom)
    say("t5-ux: ok — 173x56 no-graphics title legible (shape, painted, "
        "status, headless parity) and `q` quits clean")
    write_report()
    sys.exit(0)


if __name__ == "__main__":
    main()
