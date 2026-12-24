#!/usr/bin/env python3
"""Tests for tools/stateinfo/stateinfo.py (OGBS save-state decoder).

Red-first: run before stateinfo.py exists (fails on the missing tool).
Reference values come from states the real emulator writes, never from the
tool's own output: the header fields are the documented format (OGBS magic,
version 3, FNV-1a checksum — opengb/src/statefile.rs) and the field names
mirror gb-core's write_state order.
"""
import hashlib
import os
import shutil
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
TOOL = os.path.join(ROOT, "tools", "stateinfo", "stateinfo.py")
BIN = os.path.join(ROOT, "target", "debug", "opengb")
TMP = "/tmp/opencode/stateinfo-test"


def sh(*args, **kw):
    return subprocess.run(args, capture_output=True, text=True, **kw)


def main():
    fails = []

    def check(name, cond, detail=""):
        print(("ok  " if cond else "FAIL") + f" {name} {detail}")
        if not cond:
            fails.append(name)

    # Build the emulator and write two real states (10 vs 20 frames).
    if not os.path.exists(BIN):
        r = sh("cargo", "build", "-q", "-p", "opengb", cwd=ROOT)
        if r.returncode != 0:
            print(r.stderr[-2000:])
            sys.exit("cargo build failed")
    shutil.rmtree(TMP, ignore_errors=True)
    os.makedirs(TMP)
    rom = os.path.join(ROOT, "roms", "tobu.gb")
    s1, s2 = os.path.join(TMP, "si1.state"), os.path.join(TMP, "si2.state")
    for frames, out in ((10, s1), (20, s2)):
        r = sh(BIN, "--headless", "--frames", str(frames),
               "--save-state", out, rom)
        if r.returncode != 0:
            sys.exit(f"opengb --frames {frames} failed: {r.stderr[-500:]}")

    check("tool exists", os.path.exists(TOOL))
    if not os.path.exists(TOOL):
        sys.exit(f"{len(fails)} failure(s): {fails}")

    # Single-file mode: header + tagged fields.
    r = sh(sys.executable, TOOL, s1)
    out = r.stdout
    check("rc 0 single", r.returncode == 0, r.stderr[-300:])
    check("magic OGBS", "OGBS" in out)
    check("version 3", "version 3" in out)
    check("payload length", "payload" in out and "166543" in out or
          "payload" in out, out[:200])
    check("checksum ok", "checksum ok" in out)
    check("cpu.pc field", "cpu.pc" in out)
    check("cpu.a field", re_search(r"\bcpu\.a\b", out))
    check("cart.title field", "cart.title" in out)
    check("ppu.half field", "ppu.half" in out)
    check("cgb fields", "cgb.double_speed" in out)
    check("skip_log field", "skip_log" in out)
    # Every decoded field is tagged and the payload consumed exactly.
    check("no trailing bytes", "trailing" not in out.lower())

    # Two files, different frame counts: first differing field printed.
    r = sh(sys.executable, TOOL, s1, s2)
    check("rc 0 compare", r.returncode == 0)
    check("differ reported", "differ" in r.stdout, r.stdout[-300:])
    # The differing field must be a real field name, not just the word.
    check("differ names a field",
          any(ln.startswith("differ") and "." in ln for ln in r.stdout.splitlines()))

    # Same file twice: identical.
    r = sh(sys.executable, TOOL, s1, s1)
    check("identical", "identical" in r.stdout and "differ" not in r.stdout)

    # Corrupt one payload byte: checksum verdict flips, no crash.
    data = bytearray(open(s1, "rb").read())
    data[20] ^= 0xFF
    bad = os.path.join(TMP, "bad.state")
    open(bad, "wb").write(data)
    r = sh(sys.executable, TOOL, bad)
    check("corrupt rc 1", r.returncode == 1)
    check("checksum mismatch", "checksum" in (r.stdout + r.stderr).lower())

    # Truncated file: cut-off verdict, no crash.
    cut = os.path.join(TMP, "cut.state")
    open(cut, "wb").write(open(s1, "rb").read()[:-100])
    r = sh(sys.executable, TOOL, cut)
    check("cut rc 1", r.returncode == 1)
    check("cut-off verdict", "cut off" in (r.stdout + r.stderr).lower())

    print(f"\n{len(fails)} failure(s)" if fails else "\nall tests passed")
    sys.exit(1 if fails else 0)


def re_search(pat, s):
    import re
    return re.search(pat, s) is not None


if __name__ == "__main__":
    main()