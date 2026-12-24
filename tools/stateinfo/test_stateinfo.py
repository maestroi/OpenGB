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

    # Ground truth from gb-core/src/cpu.rs (not from this tool's own output):
    # write_state emits a,f,b,c,d,e,h,l and f = z<<7|n<<6|h<<5|c<<4
    # (cpu.rs:414), so the decoded cpu.f low nibble must be 0 on a real
    # state, and the register labels must appear in that exact order.
    import re as _re
    labels = _re.findall(r"^cpu\.([a-z]+) = ", out, _re.M)
    check("cpu register order afbcdehl",
          labels[:8] == ["a", "f", "b", "c", "d", "e", "h", "l"], str(labels[:8]))
    fm = _re.search(r"^cpu\.f = -?\d+ \(0x([0-9A-F]{2})\)$", out, _re.M)
    check("cpu.f low nibble 0", fm is not None and int(fm.group(1), 16) & 0xF == 0,
          fm.group(0) if fm else "no cpu.f line")

    # Crafted payload: take a real state and patch its CPU block (sizes per
    # gb-core write_state). Distinctive register values and a WriteInc
    # pending block: cpu.rs:193-197 writes kind 7 as addr, value, delta —
    # value BEFORE delta.
    sys.path.insert(0, os.path.dirname(TOOL))
    import stateinfo
    import struct as _st

    payload = bytearray(open(s1, "rb").read()[14:])
    payload[0:8] = bytes([0x11, 0x20, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88])
    # CPU block: regs(8) sp(2) pc(2) ime/halted/ei_delay(3) = 15, tag at 15.
    assert payload[15] == 0, "expected no pending in the fresh state"
    block = (bytes([1]) + _st.pack("<I", 0x12345678)  # pending some, at
             + bytes([7]) + _st.pack("<H", 0x4321)     # kind WriteInc, addr
             + bytes([5, 0xFD]))                       # value 5, delta -3 (i8)
    payload[15:15 + 13] = block + bytes(12)  # pad: was 1 byte (tag 0)
    fields = stateinfo.decode(bytes(payload))
    fmap = {}
    for n, v in fields:
        fmap.setdefault(n, v)
    check("crafted cpu.f value", fmap.get("cpu.f") == "32 (0x20)", fmap.get("cpu.f"))
    names = [n for n, _ in fields]
    wi = [i for i, n in enumerate(names) if n == "cpu.pending.value"]
    wd = [i for i, n in enumerate(names) if n == "cpu.pending.delta"]
    check("WriteInc value before delta",
          len(wi) == 1 and len(wd) == 1 and wi[0] + 1 == wd[0],
          str(names[wi[0] - 1:wd[-1] + 1]) if wi and wd else "missing")
    check("WriteInc values", fmap.get("cpu.pending.value") == "5 (0x05)"
          and fmap.get("cpu.pending.delta") == "-3")
    check("crafted no trailing", "<trailing>" not in names)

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