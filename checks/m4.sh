#!/bin/sh
# m4.sh — ACCEPTANCE M4: the terminal shows the game — half-block picture, status
# line with title and keys, key map works, Esc quits; a small terminal scales the
# picture to fit (T2 goal change: an 80×40 window draws a real 80×72 GB-pixel
# picture — frame line + ≥1 shape, structural per the gif ruling — no "too small"
# refusal at a usable size). The full-size saved screen is judged against the
# reference picture (top 72 terminal rows = the 160x144 frame). Exits 0 exactly
# when M4 is met.
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

./checks/fetch-test-roms.sh >/dev/null
cp test-roms/reference-dmg.png "$EVID/m4.ref.png"
cargo build -q -p gb-cli || { echo "m4: gb-cli does not build"; exit 1; }

# Small terminal (80x40): the picture scales to fit — 80x36 cells = a real
# 80x72 GB-pixel picture (frame line + at least one shape); no refusal.
printf 'wait DMG-ACID2\nsleep 2\nscreen %s/m4.small.txt\nkey Escape\nended\n' \
    "$EVID" |
    openloop play --size 80x40 -- cargo run -q -p gb-cli -- roms/dmg-acid2.gb
! head -1 "$EVID/m4.small.txt" | grep -q 'too small'
head -36 "$EVID/m4.small.txt" > "$EVID/m4.small.game.txt"
openloop look "$EVID/m4.small.game.txt" -o "$EVID/m4.small.look.png" \
    > "$EVID/m4.small.look.txt" 2>&1
grep -q 'frame 80x72' "$EVID/m4.small.look.txt"
grep -qE '^[[:space:]]+[0-9]+x[0-9]+ #' "$EVID/m4.small.look.txt"

# Real terminal: status line shows the cartridge title; exercise the key map
# (arrows=Pad, x=A, z=B, Enter=Start, Backspace=Select); save the screen; Esc
# quits. The capture is the terminal text (play's screen step strips colour).
printf 'wait DMG-ACID2\nkey Right\nkey x\nkey z\nkey Enter\nkey BSpace\nscreen %s/m4.txt\nkey Escape\nended\n' \
    "$EVID" |
    openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/dmg-acid2.gb

# Judge the picture: the top 72 terminal rows are the frame (2 GB rows per
# terminal row); the status line below is not part of the reference. look's
# exit code is not a verdict (it exits 0 on disagreement), so lookgate parses
# the agree line and demands all pixels.
head -72 "$EVID/m4.txt" > "$EVID/m4.game.txt"
openloop look "$EVID/m4.game.txt" --ref "$EVID/m4.ref.png" \
    -o "$EVID/m4.look.png" > "$EVID/m4.look.txt" 2>&1
python3 checks/lookgate.py "$EVID/m4.look.txt"

echo "m4: ok"
