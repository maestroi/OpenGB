#!/usr/bin/env python3
"""stateinfo.py — decode and compare OGBS save-state files (goal 3 tool).

Standalone python3, no deps, never part of the build. Usage:
    python3 tools/stateinfo/stateinfo.py STATE [STATE2]

Prints the header (OGBS magic, format version, payload length, checksum
verdict) and the tagged payload fields (the order gb-core's write_state
emits: CPU, MMU, PPU, skip_log). With two files, prints `identical` or the
first differing field (`differ: name ...`). Field names mirror
gb-core/src/{cpu,mmu,ppu}.rs write_state and opengb/src/statefile.rs.
"""
import hashlib
import struct
import sys

HEADER = 14  # magic(4) + version(2) + payload len(4) + checksum(4)
FNV = 0x811C9DC5


def fnv1a(data: bytes) -> int:
    h = FNV
    for b in data:
        h ^= b
        h = (h * 0x01000193) & 0xFFFFFFFF
    return h


class R:
    def __init__(self, b: bytes):
        self.b = b
        self.i = 0

    def take(self, n):
        if self.i + n > len(self.b):
            raise IndexError
        s = self.b[self.i:self.i + n]
        self.i += n
        return s

    def u8(self):
        return self.take(1)[0]

    def i8(self):
        return struct.unpack("b", self.take(1))[0]

    def u16(self):
        return struct.unpack("<H", self.take(2))[0]

    def u32(self):
        return struct.unpack("<I", self.take(4))[0]


def blob(name, r, n, out):
    b = r.take(n)
    out.append((name, f"[{n}] sha1={hashlib.sha1(b).hexdigest()}"))


def vec(name, r, out):
    n = r.u32()
    b = r.take(n)
    out.append((name, f"len={n} sha1={hashlib.sha1(b).hexdigest()}"))


def decode(payload: bytes):
    """Decode the v3 payload into ordered (field, value) pairs."""
    out = []
    r = R(payload)

    def u8(name, signed=False):
        v = r.i8() if signed else r.u8()
        out.append((name, f"{v} (0x{v & 0xFF:02X})" if not signed else f"{v}"))

    def u16(name):
        v = r.u16()
        out.append((name, f"0x{v:04X}"))

    def u32(name):
        v = r.u32()
        out.append((name, f"0x{v:08X}"))

    # --- CPU (gb-core/src/cpu.rs write_state) ---
    for reg in "afbcdehl":
        u8(f"cpu.{reg}")
    u16("cpu.sp")
    u16("cpu.pc")
    u8("cpu.ime")
    u8("cpu.halted")
    u8("cpu.ei_delay")
    tag = r.u8()
    if tag == 1:
        u32("cpu.pending.at")
        kind = r.u8()
        out.append(("cpu.pending.kind", f"{kind}"))
        addr = {0: "ReadA", 1: "ReadAInc", 2: "ReadR", 3: "Alu", 4: "Bit",
                5: "ModifyRead", 6: "Write", 7: "WriteInc", 8: "ModifyWrite"}[kind]
        u16("cpu.pending.addr")
        # WriteInc (kind 7) writes value before delta (cpu.rs:193-197);
        # ReadAInc (kind 1) has delta only.
        if kind == 7:
            u8("cpu.pending.value")
        if kind in (1, 7):
            u8("cpu.pending.delta", signed=True)
        if kind == 2:
            u8("cpu.pending.reg")
        if kind in (3, 4, 5):
            u8("cpu.pending.op")
        if kind == 5:
            u32("cpu.pending.write_at")
            u8("cpu.pending.cb")
        if kind in (6, 8):
            u8("cpu.pending.value")
    else:
        out.append(("cpu.pending", "none"))

    # --- MMU (gb-core/src/mmu.rs write_state) ---
    blob("mmu.vram", r, 0x8000, out)
    u8("mmu.vram_bank")
    blob("mmu.wram", r, 0x8000, out)
    u8("mmu.wram_bank")
    blob("mmu.hram", r, 0x7F, out)
    blob("mmu.io", r, 0x80, out)
    blob("mmu.oam", r, 0xA0, out)
    u8("mmu.ie")
    u16("mmu.sys")
    u8("mmu.timer_prev")
    u32("mmu.reload_in")
    u8("mmu.buttons")
    vec("mmu.serial_out", r, out)
    st = r.u8()
    out.append(("mmu.serial", "active" if st else "none"))
    if st:
        u32("mmu.serial.cycles_left")
        u8("mmu.serial.sb")
    vec("mmu.serial_queue", r, out)
    t = r.take(0x0F)
    out.append(("cart.title", repr(t.decode("latin-1").rstrip("\0"))))
    u16("cart.rom_bank")
    u8("cart.rom_bank_hi")
    u8("cart.ram_bank")
    u8("cart.mode1")
    u8("cart.ram_on")
    blob("cart.rtc", r, 5, out)
    blob("cart.rtc_latched", r, 5, out)
    u8("cart.latch_armed")
    vec("cart.ram", r, out)
    u8("cart.ppu_mode")
    u8("cart.dma_active")
    u16("cart.dma_src")
    u8("cart.dma_idx")
    u32("cart.dma_phase")
    # CGB fields (M4a)
    blob("cgb.cram", r, 0x80, out)
    u8("cgb.bgpi")
    u8("cgb.obpi")
    u8("cgb.spd")
    u8("cgb.double_speed")
    u16("cgb.vdma_src")
    u16("cgb.vdma_dst")
    u16("cgb.vdma_left")
    u8("cgb.vdma_active")
    u8("cgb.vdma_hdma")
    u8("cgb.vdma_report")
    u32("cgb.stop_pause")

    # --- PPU (gb-core/src/ppu.rs write_state) ---
    u32("ppu.half")
    u8("ppu.ly")
    blob("ppu.frame", r, 160 * 144, out)
    blob("ppu.colors", r, 160 * 144, out)
    blob("ppu.rgb", r, 160 * 144 * 2, out)
    u8("ppu.window_line")
    u8("ppu.wy_latched")
    u8("ppu.mode")

    u8("skip_log")
    if r.i != len(payload):
        out.append(("<trailing>", f"{len(payload) - r.i} byte(s)"))
    return out


def main():
    if len(sys.argv) < 2 or len(sys.argv) > 3:
        print(__doc__.strip().splitlines()[4].strip())
        return 2
    p1 = sys.argv[1]
    try:
        d1 = open(p1, "rb").read()
    except OSError as e:
        print(f"{p1}: cannot read: {e}")
        return 1
    if len(d1) < 4 or d1[:4] != b"OGBS":
        print(f"{p1}: not an OpenGB state file")
        return 1
    if len(d1) < HEADER:
        print(f"{p1}: state file is cut off")
        return 1
    ver, want, stored = struct.unpack("<HII", d1[4:HEADER])
    print(f"{p1}: OGBS magic ok")
    print(f"version {ver}")
    if ver != 3:
        # Only version 3's header (and payload layout) is known here;
        # older files keep their own header shape, so say so and stop.
        print(f"fields decoded for version 3 only; this file is version {ver}")
        return 0
    payload = d1[HEADER:]
    if len(payload) != want:
        verdict = "cut off" if len(payload) < want else f"trailing bytes ({len(payload) - want})"
        print(f"payload length {want} stored, {len(payload)} present: {verdict}")
        if len(payload) < want:
            return 1
    else:
        print(f"payload length {want}")
    ok = fnv1a(payload) == stored
    print(f"checksum {'ok' if ok else f'mismatch (stored 0x{stored:08X}, computed 0x{fnv1a(payload):08X})'}")
    if not ok:
        print(f"{p1}: state file is damaged (checksum mismatch)")
        return 1
    f1 = decode(payload)
    for name, val in f1:
        print(f"{name} = {val}")
    if len(sys.argv) == 2:
        return 0
    p2 = sys.argv[2]
    try:
        d2 = open(p2, "rb").read()
    except OSError as e:
        print(f"{p2}: cannot read: {e}")
        return 1
    if len(d2) < HEADER or d2[:4] != b"OGBS":
        print(f"{p2}: not a decodable OGBS state file")
        return 1
    if struct.unpack("<H", d2[4:6])[0] != 3:
        print(f"{p2}: version {struct.unpack('<H', d2[4:6])[0]}, only version 3 is compared")
        return 1
    f2 = decode(d2[HEADER:])
    if len(f1) != len(f2):
        print(f"differ: field count {len(f1)} vs {len(f2)}")
        return 0
    for (n1, v1), (n2, v2) in zip(f1, f2):
        if n1 != n2 or v1 != v2:
            print(f"differ: {n1}: {v1} != {v2}")
            return 0
    print("identical")
    return 0


if __name__ == "__main__":
    sys.exit(main())