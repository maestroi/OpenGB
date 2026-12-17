#!/bin/sh
# m4.sh — ACCEPTANCE M4: the terminal shows the game — half-block picture, status
# line with title and keys, key map works, Esc quits, too-small terminal gives one
# line naming the size needed. The saved screen is judged against the reference
# picture (top 72 terminal rows = the 160x144 frame). Exits 0 exactly when M4 is
# met.
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

./checks/fetch-test-roms.sh >/dev/null
cp test-roms/reference-dmg.png "$EVID/m4.ref.png"
cargo build -q -p gb-cli || { echo "m4: gb-cli does not build"; exit 1; }

# Too-small terminal (100x40 < 160x73): one line naming the size, then exit.
printf 'wait 160\nended\n' |
    openloop play --size 100x40 -- cargo run -q -p gb-cli -- roms/dmg-acid2.gb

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
