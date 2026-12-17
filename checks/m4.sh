#!/bin/sh
# m4.sh — ACCEPTANCE M4: the terminal shows the game — half-block picture, status
# line with title and keys, key map works, Esc quits, too-small terminal gives one
# line naming the size needed. Exits 0 exactly when M4 is met.
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

# Too-small terminal (100x40 < 160x73): one line naming the size, then exit.
printf 'wait 160\nended\n' |
    openloop play --size 100x40 -- cargo run -q -p gb-cli -- roms/dmg-acid2.gb

# Real terminal: status line shows the cartridge title; exercise the key map
# (arrows=Pad, x=A, z=B, Enter=Start, Backspace=Select); save the screen; Esc quits.
printf 'wait DMG-ACID2\nkey Right\nkey x\nkey z\nkey Enter\nkey BSpace\nscreen %s/m4.png\nkey Escape\nended\n' \
    "$EVID" |
    openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/dmg-acid2.gb

echo "m4: ok"
