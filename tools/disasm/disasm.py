#!/usr/bin/env python3
"""disasm.py — minimal LR35902 linear disassembler for inspecting test ROMs.

Usage: disasm.py ROM START_HEX [LENGTH_HEX]   (image offsets)
Prints `ADDR: BYTES  MNEMONIC`. Data-only inspection tool — never part of
the build (TOOLS.md).
"""
import sys

R = ["b", "c", "d", "e", "h", "l", "(hl)", "a"]
CC = ["nz", "z", "nc", "c"]

N = {}
N[0x00] = "nop"
N[0x07] = "rlca"
N[0x0F] = "rrca"
N[0x17] = "rla"
N[0x1F] = "rra"
N[0x27] = "daa"
N[0x2F] = "cpl"
N[0x37] = "scf"
N[0x3F] = "ccf"
N[0x10] = "stop"
N[0x76] = "halt"
N[0xFB] = "ei"
N[0xF3] = "di"
N[0xC9] = "ret"
N[0xD9] = "ret?"
N[0xE9] = "jp hl"
N[0xF8] = "ld hl,sp+$%02X"
N[0xF9] = "ld sp,hl"
for i in range(0x01, 0x04):
    pass
N[0x01] = "ld bc,#$%02X%02X"
N[0x02] = "ld (bc),a"
N[0x03] = "inc bc"
N[0x04] = "inc b"
N[0x05] = "dec b"
N[0x06] = "ld b,#$%02X"
N[0x08] = "ld (#$%02X%02X),sp"
N[0x09] = "add hl,bc"
N[0x0A] = "ld a,(bc)"
N[0x0B] = "dec bc"
N[0x0C] = "inc c"
N[0x0D] = "dec c"
N[0x0E] = "ld c,#$%02X"
N[0x11] = "ld de,#$%02X%02X"
N[0x12] = "ld (de),a"
N[0x13] = "inc de"
N[0x14] = "inc d"
N[0x15] = "dec d"
N[0x16] = "ld d,#$%02X"
N[0x18] = "jr $%+d"
N[0x19] = "add hl,de"
N[0x1A] = "ld a,(de)"
N[0x1B] = "dec de"
N[0x1C] = "inc e"
N[0x1D] = "dec e"
N[0x1E] = "ld e,#$%02X"
N[0x20] = "jr %s,$%+d"
N[0x21] = "ld hl,#$%02X%02X"
N[0x22] = "ld (hl+),a"
N[0x23] = "inc hl"
N[0x24] = "inc h"
N[0x25] = "dec h"
N[0x26] = "ld h,#$%02X"
N[0x28] = "jr %s,$%+d"
N[0x29] = "add hl,hl"
N[0x2A] = "ld a,(hl+)"
N[0x2B] = "dec hl"
N[0x2C] = "inc l"
N[0x2D] = "dec l"
N[0x2E] = "ld l,#$%02X"
N[0x30] = "jr %s,$%+d"
N[0x31] = "ld sp,#$%02X%02X"
N[0x32] = "ld (hl-),a"
N[0x33] = "inc sp"
N[0x34] = "inc (hl)"
N[0x35] = "dec (hl)"
N[0x36] = "ld (hl),#$%02X"
N[0x38] = "jr %s,$%+d"
N[0x39] = "add hl,sp"
N[0x3A] = "ld a,(hl-)"
N[0x3B] = "dec sp"
N[0x3C] = "inc a"
N[0x3D] = "dec a"
N[0x3E] = "ld a,#$%02X"
for i in range(0x40, 0x80):
    N[i] = "ld %s,%s" % (R[(i >> 3) & 7], R[i & 7])
for i in range(0x80, 0x88):
    N[i] = "add a,%s" % R[i & 7]
for i in range(0x88, 0x90):
    N[i] = "adc a,%s" % R[i & 7]
for i in range(0x90, 0x98):
    N[i] = "sub a,%s" % R[i & 7]
for i in range(0x98, 0xA0):
    N[i] = "sbc a,%s" % R[i & 7]
for i in range(0xA0, 0xA8):
    N[i] = "and a,%s" % R[i & 7]
for i in range(0xA8, 0xB0):
    N[i] = "xor a,%s" % R[i & 7]
for i in range(0xB0, 0xB8):
    N[i] = "or a,%s" % R[i & 7]
for i in range(0xB8, 0xC0):
    N[i] = "cp a,%s" % R[i & 7]
N[0xC0] = "ret %s"
N[0xC1] = "pop bc"
N[0xC2] = "jp %s,$%02X%02X"
N[0xC3] = "jp $%02X%02X"
N[0xC4] = "call %s,$%02X%02X"
N[0xC5] = "push bc"
N[0xC6] = "add a,#$%02X"
N[0xC7] = "rst $00"
N[0xC8] = "ret %s"
N[0xC9] = "ret"
N[0xCA] = "jp %s,$%02X%02X"
N[0xCB] = "cb $%02X"
N[0xCC] = "call %s,$%02X%02X"
N[0xCD] = "call $%02X%02X"
N[0xCE] = "adc a,#$%02X"
N[0xCF] = "rst $08"
N[0xD0] = "ret %s"
N[0xD1] = "pop de"
N[0xD2] = "jp %s,$%02X%02X"
N[0xD4] = "call %s,$%02X%02X"
N[0xD5] = "push de"
N[0xD6] = "sub a,#$%02X"
N[0xD7] = "rst $10"
N[0xD8] = "ret %s"
N[0xD9] = "ret?"
N[0xDA] = "jp %s,$%02X%02X"
N[0xDC] = "call %s,$%02X%02X"
N[0xDE] = "sbc a,#$%02X"
N[0xDF] = "rst $18"
N[0xE0] = "ldh ($%02X),a"
N[0xE1] = "pop hl"
N[0xE2] = "ld ($%02X),a"  # unused form: ldh (c),a handled via 0xE0
N[0xE5] = "push hl"
N[0xE6] = "and a,#$%02X"
N[0xE7] = "rst $20"
N[0xE8] = "add sp,%+d"
N[0xE9] = "jp hl"
N[0xEA] = "ld ($%02X%02X),a"
N[0xEB] = "dec de?"
N[0xEE] = "xor a,#$%02X"
N[0xEF] = "rst $28"
N[0xF0] = "ldh a,($%02X)"
N[0xF1] = "pop af"
N[0xF2] = "ld a,(c)"  # ld (bc),a family: actually ldh a,(c)
N[0xF5] = "push af"
N[0xF6] = "or a,#$%02X"
N[0xF7] = "rst $30"
N[0xFA] = "ld a,($%02X%02X)"
N[0xFE] = "cp a,#$%02X"
N[0xFF] = "rst $38"
# conditional fills
for k, cc in enumerate(CC):
    N[0xC0 + k * 8] = "ret " + cc
    N[0xC2 + k * 8] = "jp " + cc + ",$%02X%02X"
    N[0xC4 + k * 8] = "call " + cc + ",$%02X%02X"
N[0x20] = "jr nz,$%+d"
N[0x28] = "jr z,$%+d"
N[0x30] = "jr nc,$%+d"
N[0x38] = "jr c,$%+d"
N[0xE2] = "ldh (c),a"
N[0xF2] = "ldh a,(c)"

CB = {}
for r in range(8):
    for op, nm in ((0x00, "rlc"), (0x08, "rrc"), (0x10, "rl"), (0x18, "rr"),
                   (0x20, "sla"), (0x28, "sra"), (0x30, "swap"), (0x38, "srl")):
        CB[op + r] = "%s %s" % (nm, R[r])
    for bit in range(8):
        CB[0x40 + bit * 8 + r] = "bit %d,%s" % (bit, R[r])
        CB[0x80 + bit * 8 + r] = "res %d,%s" % (bit, R[r])
        CB[0xC0 + bit * 8 + r] = "set %d,%s" % (bit, R[r])

def main():
    rom = open(sys.argv[1], "rb").read()
    start = int(sys.argv[2], 16)
    end = start + (int(sys.argv[3], 16) if len(sys.argv) > 3 else 0x100)
    pc = start
    while pc < end and pc < len(rom):
        op = rom[pc]
        b = [rom[pc + k] if pc + k < len(rom) else 0 for k in range(3)]
        if op == 0xCB:
            txt = CB.get(b[1], "cb??")
            n = 2
        elif op in N:
            fmt = N[op]
            if "%02X%02X" in fmt:
                txt = fmt % (b[2], b[1])
            elif "%+d" in fmt:
                txt = fmt % (b[0] - 256 if b[0] > 127 else b[0])
            elif "%02X" in fmt:
                txt = fmt % b[1]
            else:
                txt = fmt
            n = 3 if "%02X%02X" in fmt else 2
        else:
            txt = "db $%02X" % op
            n = 1
        print("%04X: %02X %02X %02X  %s" % (pc, op, b[1], b[2], txt))
        pc += n

if __name__ == "__main__":
    main()