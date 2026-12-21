#!/bin/sh
# m8.sh — ACCEPTANCE M8 (MVP): Libbet plays in the terminal: title screen,
# the tutorial floor "Closet", rolling with the arrows lays a track, the
# A+B+Select+Start reset combo returns to the title, Esc quits cleanly.
# The saved floor screen is judged structurally (full frame plus a tall floor
# shape; the REFERENCES gif cannot be a pixel reference — see NOTES.md).
# Jump (X + arrow) is pressed here, but on the tutorial closet it is an
# invalid move by game design (no holes: every A+arrow combination leaves the
# frame unchanged while arrow-only moves it), so no gate pins its pixels.
# --pace 0: the reset combo is four keys held together; the default 100 ms
# pace spaces them past the 250 ms key hold, so they never overlap.
# Gate 2 presses Up and then the other arrows: each floor's layout is seeded
# per boot (rand() ^ nmis at Start), so one direction can be walled (verified:
# a seeded floor with Up/Down blocked while Left/Right moved the marble).
# GOAL.md's wording is "roll with the arrows" — any of them — so the gate is
# "some roll capture differs from the rest capture", not "Up specifically".
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

./checks/fetch-test-roms.sh >/dev/null
cargo build -q -p opengb || { echo "m8: opengb does not build"; exit 1; }

printf 'wait LIBBET\nsleep 9\nscreen %s/m8.title.txt\nkey Enter\nsleep 3\nscreen %s/m8.rest.txt\nkey Up\nsleep 1\nscreen %s/m8.roll.txt\nkey Left\nsleep 1\nscreen %s/m8.roll2.txt\nkey Right\nsleep 1\nscreen %s/m8.roll3.txt\nkey Down\nsleep 1\nscreen %s/m8.roll4.txt\nkey x\nkey Left\nsleep 0.5\nscreen %s/m8.jump.txt\nkey Enter BSpace x z\nsleep 10\nscreen %s/m8.reset.txt\nkey Escape\nended\n' \
    "$EVID" "$EVID" "$EVID" "$EVID" "$EVID" "$EVID" "$EVID" "$EVID" |
    openloop play --size 160x80 --pace 0 -- cargo run -q -p opengb -- roms/libbet.gb

# Gate 2 — rolling moved the marble: the first roll capture that differs from
# the pre-roll one (the tutorial closet lays a track per roll, 0/04 -> 1/04).
ROLL=""
for c in roll roll2 roll3 roll4; do
    cmp -s "$EVID/m8.rest.txt" "$EVID/m8.$c.txt" || { ROLL="$c"; break; }
done
[ -n "$ROLL" ] || { echo "m8: no roll moved the marble"; exit 1; }

# Gate 1 — the roll capture is a real floor: one full 160x144 frame with a
# shape at least 64 rows tall (the closet's walls). look rejects a blank
# capture outright; the title screen or a status line alone has no such shape.
head -72 "$EVID/m8.$ROLL.txt" > "$EVID/m8.game.txt"
openloop look "$EVID/m8.game.txt" -o "$EVID/m8.look.png" > "$EVID/m8.look.txt" 2>&1
python3 checks/lookshape.py "$EVID/m8.look.txt" 64

# Gate 3 — the reset combo returned to the title: after A+B+Select+Start the
# screen is the boot title again (static; captured before Start), not the
# floor. A combo that does nothing leaves the floor capture here.
cmp -s "$EVID/m8.reset.txt" "$EVID/m8.title.txt" || { echo "m8: reset combo did not return to the title"; exit 1; }

echo "m8: ok"
