#!/bin/sh
# m8.sh — ACCEPTANCE M8 (MVP): Libbet plays in the terminal — title screen, roll
# with arrows, jump with X + arrow, reset combo returns to the title, Esc quits.
# The saved screen is judged structurally (full frame with tall floor shapes;
# see NOTES.md for why the gif cannot be a pixel reference). Exits 0 exactly
# when M8 is met. (M8a/M8 pin the exact title text and steps.)
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

./checks/fetch-test-roms.sh >/dev/null
cargo build -q -p gb-cli || { echo "m8: gb-cli does not build"; exit 1; }

printf 'wait Libbet\nkey Right\nkey x\nkey Right\nscreen %s/m8.txt\nkey Enter BSpace x z\nwait Libbet\nkey Escape\nended\n' \
    "$EVID" |
    openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb

# Judge the saved screen: the top 72 terminal rows are the 160x144 frame. The
# Libbet gif in REFERENCES.md cannot serve as a pixel reference here — look's
# lit/unlit compare gives 0% even for a capture built from its own floor frame
# (see NOTES.md) — so the gate is structural: a full 160x144 frame with at
# least one shape 64 rows tall (the floor's walls). A blank capture is rejected
# by look outright; garbage or a status line alone has no such shape.
head -72 "$EVID/m8.txt" > "$EVID/m8.game.txt"
openloop look "$EVID/m8.game.txt" -o "$EVID/m8.look.png" > "$EVID/m8.look.txt" 2>&1
python3 checks/lookshape.py "$EVID/m8.look.txt" 64

echo "m8: ok"
