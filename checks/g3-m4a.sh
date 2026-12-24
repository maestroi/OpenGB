#!/bin/sh
# g3-m4a.sh — goal 3 M4a: colour games render in colour (GOAL outcome 4,
# first leg). cgb-acid2.gbc ($0143=$C0, colour only) boots as CGB and draws
# its picture in colour: the headless --screenshot is a truecolour PNG
# (Pillow reads the mode independently — never opengb's own encoder) and
# pixel-identical in colour to the ROM's own reference.png (160x144,
# fetched per REFERENCES.md into the git-ignored test-roms/, sha1-checked),
# judged by the independent checks/png.py cmp. The picture is static once
# drawn, so 300 frames is the same picture as any later count. The earlier
# goals' ROM regressions stay in their own CHECKS bullets, not re-run here.
set -eu
cd "$(dirname "$0")/.."
cargo build -q -p opengb
BIN=./target/debug/opengb
ROM=roms/cgb-acid2.gbc
[ -f "$ROM" ] || { echo "g3-m4a: $ROM missing"; exit 1; }

# The reference picture, fetched per REFERENCES.md (never committed).
REF=test-roms/reference-cgb.png
REF_SHA1=721ee8b6f4713ba4949e25c31096071082869807
if [ ! -f "$REF" ]; then
    curl -fsSL -o "$REF" \
        https://raw.githubusercontent.com/mattcurrie/cgb-acid2/master/img/reference.png
fi
echo "$REF_SHA1  $REF" | sha1sum -c --status ||
    { echo "g3-m4a: $REF sha1 mismatch"; exit 1; }

D=/tmp/opencode/g3-m4a
rm -rf "$D"
mkdir -p "$D"
"$BIN" --headless --frames 300 --screenshot "$D/shot.png" "$ROM"

# A 160x144 truecolour PNG (greyscale is mode "L"): read by Pillow.
python3 -c 'import sys
from PIL import Image
im = Image.open(sys.argv[1])
sys.exit(0 if im.mode == "RGB" and im.size == (160, 144) else 1)' \
    "$D/shot.png" ||
    { echo "g3-m4a: screenshot is not a 160x144 truecolour PNG"; exit 1; }

# Pixel-identical in colour to the reference, judged independently.
python3 checks/png.py cmp "$D/shot.png" "$REF" ||
    { echo "g3-m4a: screenshot differs from the reference"; exit 1; }

echo "g3-m4a: ok"