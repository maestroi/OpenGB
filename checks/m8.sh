#!/bin/sh
# m8.sh — ACCEPTANCE M8 (MVP): Libbet plays in the terminal — title screen, roll
# with arrows, jump with X + arrow, reset combo returns to the title, Esc quits.
# Exits 0 exactly when M8 is met. (M8a/M8 pin the exact title text and steps.)
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

printf 'wait Libbet\nkey Right\nkey x\nkey Right\nscreen %s/m8.png\nkey Enter BSpace x z\nwait Libbet\nkey Escape\nended\n' \
    "$EVID" |
    openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb

echo "m8: ok"
