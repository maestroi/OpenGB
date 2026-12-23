#!/bin/sh
# m10_local.sh — m10-local: ACCEPTANCE M10 release play, proved locally
# from a fresh clone with the `opengb` binary (GOAL.md: "The command is now
# `opengb` … `gb-cli` is not kept as a second name"). No tag, push, merge
# or published release is required or permitted (PLAN.md header local-proof
# ruling).
#
# Legs:
#  1. ./checks/acceptance-m10.sh — workflows parse, the release workflow
#     declares its v* trigger + opengb asset, CI fetches/runs Mooneye +
#     mem_timing, the manifest version re-proves from a fresh clone.
#  2. A fresh clone's RELEASE opengb binary plays roms/libbet.gb through
#     `openloop play --size 160x80 --pace 0` (t6 floor-entry timing: the
#     title is responsive ~9 s in, Start, then ~12 s to the seeded floor —
#     a single Enter right after `wait LIBBET` lands in the copyright
#     phase, NOTES.md part-3).
#  3. Key leg: at least one arrow roll differs from the rest capture (the
#     floor is seeded `rand() ^ nmis`, so one direction can be walled —
#     the check tries all four, as checks/m8.sh did).
#  4. Picture leg (re-specified): the rest capture is the tutorial floor
#     under a t6-style structural judge (checks/m10_local.py), thresholds
#     measured on the current build — NOT the old `lookshape.py 64`, which
#     no boot phase can reach (play scene tallest 82x13, headless floor
#     160x51; NOTES.md part-3 re-verification).
set -eu
cd "$(dirname "$0")/.."

./checks/acceptance-m10.sh

CLONE=/tmp/opencode/m10-local
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

rm -rf "$CLONE"
git clone -q . "$CLONE"
cargo build -q --release --manifest-path "$CLONE/Cargo.toml" -p opengb
BIN="$CLONE/target/release/opengb"
test -x "$BIN" || { echo "m10-local: fresh clone produced no opengb binary"; exit 1; }

printf 'wait LIBBET\nsleep 9\nscreen %s/m10.title.txt\nkey Enter\nsleep 12\nscreen %s/m10.rest.txt\nkey Up\nsleep 1\nscreen %s/m10.r1.txt\nkey Right\nsleep 1\nscreen %s/m10.r2.txt\nkey Down\nsleep 1\nscreen %s/m10.r3.txt\nkey Left\nsleep 1\nscreen %s/m10.r4.txt\nkey q\nended\n' \
    "$EVID" "$EVID" "$EVID" "$EVID" "$EVID" "$EVID" |
    openloop play --size 160x80 --pace 0 -- "$BIN" roms/libbet.gb

# Key leg — a roll moved the marble on the seeded floor.
ROLLED=""
for c in r1 r2 r3 r4; do
    cmp -s "$EVID/m10.rest.txt" "$EVID/m10.$c.txt" || { ROLLED=$c; break; }
done
[ -n "$ROLLED" ] || { echo "m10-local: no roll moved the marble"; exit 1; }

# Picture leg — the rest capture is the floor, structurally.
head -72 "$EVID/m10.rest.txt" > "$EVID/m10.rest.game.txt"
head -72 "$EVID/m10.title.txt" > "$EVID/m10.title.game.txt"
openloop look "$EVID/m10.rest.game.txt" -o "$EVID/m10.rest.png" >/dev/null 2>&1
openloop look "$EVID/m10.title.game.txt" -o "$EVID/m10.title.png" >/dev/null 2>&1
python3 checks/m10_local.py "$EVID/m10.rest.png" "$EVID/m10.title.png"

echo "m10-local: ok (rolled=$ROLLED)"