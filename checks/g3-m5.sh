#!/bin/sh
# g3-m5.sh — goal 3 M5: Geometrix plays in colour (GOAL outcome 5).
# geometrix.gbc ($0143=$80 → CGB, MBC5+RAM+BATTERY, fetched per
# REFERENCES.md into the git-ignored test-roms/, sha1-checked) boots and
# renders: its title and play screens carry the colours of the two upper
# pictures of screenshots.png (fetched per REFERENCES.md, sha1-checked —
# the upper two are the colour pictures, the lower two the grey Game Boy).
# Both PNGs are read by Pillow (never opengb's encoder) and their palettes
# compared at 5 bits/channel: our colours must all appear in the reference
# (ours-only = 0), at most 2 reference colours may be missing (the reference
# was shot on hardware whose palette RAM differs slightly), and the shared
# set must be large (a grey or wrong screen fails). Then the controls the
# readme lists: arrows move the cursor, A (X) swaps, B (Z) rotates, Start
# (Enter) pauses — headless --input scripts must change the picture. With the game running,
# --dump-state shows the PC in game code and not halted (on the title the
# game legitimately sits in its own HALT power-save loop, so the PC leg
# applies Start first). The earlier goals' ROM regressions stay in their own
# CHECKS bullets, not re-run here.
set -eu
cd "$(dirname "$0")/.."
cargo build -q -p opengb
BIN=./target/debug/opengb
ROM=test-roms/geometrix.gbc
if [ ! -f "$ROM" ]; then
    curl -fsSL -o "$ROM" \
        https://raw.githubusercontent.com/gbdev/database/master/entries/geometrix/geometrix.gbc
fi
echo "634abc5f16ccc20696d428457dd3f9b7249c0942  $ROM" | sha1sum -c --status ||
    { echo "g3-m5: $ROM sha1 mismatch"; exit 1; }
REF=test-roms/geometrix-screenshots.png
REF_SHA1=2045fe44c4df1146d0ccdffd079f1b1f02bb1d84
if [ ! -f "$REF" ]; then
    curl -fsSL -o "$REF" \
        https://raw.githubusercontent.com/AntonioND/geometrix/master/screenshots.png
fi
echo "$REF_SHA1  $REF" | sha1sum -c --status ||
    { echo "g3-m5: $REF sha1 mismatch"; exit 1; }

D=/tmp/opencode/g3-m5
rm -rf "$D"
mkdir -p "$D"
# Start at frame 30, released at 45: title -> play (readme: Start pauses,
# and the game waits at the title for a key).
printf '30 0x08\n45 0x00\n' > "$D/start.input"
"$BIN" --headless --frames 300 --screenshot "$D/title.png" "$ROM" ||
    { echo "g3-m5: title run failed"; exit 1; }
"$BIN" --headless --frames 300 --input "$D/start.input" --screenshot "$D/play.png" "$ROM" ||
    { echo "g3-m5: play run failed"; exit 1; }
# Arrows move the cursor (BTN_RIGHT), X swaps (BTN_A), B rotates (BTN_B),
# Enter pauses (BTN_START).
printf '30 0x08\n45 0x00\n100 0x10\n160 0x00\n' > "$D/right.input"
printf '30 0x08\n45 0x00\n100 0x01\n115 0x00\n' > "$D/x.input"
printf '30 0x08\n45 0x00\n100 0x02\n115 0x00\n' > "$D/b.input"
printf '30 0x08\n45 0x00\n100 0x08\n400 0x00\n' > "$D/enter.input"
"$BIN" --headless --frames 300 --input "$D/right.input" --screenshot "$D/right.png" "$ROM" ||
    { echo "g3-m5: right run failed"; exit 1; }
"$BIN" --headless --frames 300 --input "$D/x.input" --screenshot "$D/x.png" "$ROM" ||
    { echo "g3-m5: x run failed"; exit 1; }
"$BIN" --headless --frames 300 --input "$D/b.input" --screenshot "$D/b.png" "$ROM" ||
    { echo "g3-m5: b run failed"; exit 1; }
"$BIN" --headless --frames 300 --input "$D/enter.input" --screenshot "$D/enter.png" "$ROM" ||
    { echo "g3-m5: enter run failed"; exit 1; }
# PC leg: game running (Start applied), CPU executing game code.
"$BIN" --headless --frames 600 --input "$D/start.input" --dump-state "$D/dump.txt" "$ROM" ||
    { echo "g3-m5: dump run failed"; exit 1; }

python3 - "$D" "$REF" <<'EOF' || exit 1
import sys
from PIL import Image

d, ref_path = sys.argv[1], sys.argv[2]

def load(name):
    im = Image.open(f"{d}/{name}").convert("RGB")
    assert im.size == (160, 144), f"{name}: {im.size} != 160x144"
    return im

def q5(im, box=None):
    if box:
        im = im.crop(box)
    return {tuple(v >> 3 for v in c[1]) for c in im.getcolors(maxcolors=1 << 16)}

title, play = load("title.png"), load("play.png")
ref = Image.open(ref_path).convert("RGB")
# The four pictures are 320x288 (2x) in a 660x596 sheet; the upper two are
# the colour pictures (REFERENCES.md): title top-left, play top-right.
screens = [("title", title, (10, 10, 330, 298)),
           ("play", play, (340, 10, 660, 298))]
for name, im, box in screens:
    ours, theirs = q5(im), q5(ref, box)
    only_us, only_ref, shared = ours - theirs, theirs - ours, ours & theirs
    print(f"{name}: shared={len(shared)} ours-only={len(only_us)} ref-only={len(only_ref)}")
    if only_us:
        print(f"g3-m5: {name} shows colours the reference does not: {sorted(only_us)[:6]}")
        sys.exit(1)
    if len(only_ref) > 2:
        print(f"g3-m5: {name} lacks too many reference colours: {sorted(only_ref)[:6]}")
        sys.exit(1)
    if len(shared) < 15:
        print(f"g3-m5: {name} palette does not match the reference (shared={len(shared)})")
        sys.exit(1)

def diff(a, b):
    ia, ib = Image.open(f"{d}/{a}").convert("RGB"), Image.open(f"{d}/{b}").convert("RGB")
    return sum(1 for p, q in zip(ia.getdata(), ib.getdata()) if p != q)

for name, lo in (("right", 50), ("x", 50), ("b", 50), ("enter", 1000)):
    n = diff(f"{name}.png", "play.png")
    print(f"{name} vs play: {n} pixels differ")
    if n < lo:
        print(f"g3-m5: {name} did not change the picture ({n} < {lo})")
        sys.exit(1)

kv = dict(line.strip().split("=", 1) for line in open(f"{d}/dump.txt") if "=" in line)
pc = int(kv["pc"], 16)
print(f"dump: pc={kv['pc']} halted={kv['halted']}")
if pc < 0x0150 or kv["halted"] != "false":
    print("g3-m5: CPU is not executing game code (pc too low or halted)")
    sys.exit(1)
EOF

echo "g3-m5: ok"