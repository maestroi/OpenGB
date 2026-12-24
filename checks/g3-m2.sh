#!/bin/sh
# g3-m2.sh — goal 3 M2: F5/F9 live save states in the terminal (GOAL.md
# "How a person uses it"). ROM: libbet — its title is static from ~f110
# and responsive to Start ~9 s in (checks/m10_local.sh's timing), so the
# picture at the F5 moment is a stable ground to return to.
# Legs:
#  1. play, F5 at the title: status says STATE SAVED, libbet.state is
#     written next to the ROM (OGBS magic), picture unchanged at the save;
#  2. Enter plays on: the picture differs from the save moment (the
#     comparisons below are not vacuous);
#  3. quit, relaunch, F9: status says STATE LOADED and the picture is the
#     save moment's again — the exact moment, after a restart;
#  4. a folder without a state: F9 says NO STATE and the game goes on;
#  5. --help and the status line list F5, F9 and p.
set -eu
cd "$(dirname "$0")/.."
cargo build -q -p opengb
BIN=./target/debug/opengb
D=/tmp/opencode/g3-m2
rm -rf "$D"
mkdir -p "$D"
cp roms/libbet.gb "$D/libbet.gb"

# Leg 1+2: F5 at the title, then play on.
printf 'wait LIBBET\nsleep 9\nscreen %s/a.txt\nkey F5\nwait STATE SAVED\nscreen %s/b.txt\nkey Enter\nsleep 12\nscreen %s/c.txt\nkey q\nended\n' \
    "$D" "$D" "$D" |
    openloop play --size 160x80 -- "$BIN" "$D/libbet.gb"
# Picture rows only (status is row 73; m10_local.sh's head -72).
head -72 "$D/a.txt" > "$D/a.pic"
head -72 "$D/b.txt" > "$D/b.pic"
head -72 "$D/c.txt" > "$D/c.pic"
cmp "$D/a.pic" "$D/b.pic" # the picture at the save moment stands still
! cmp -s "$D/b.pic" "$D/c.pic" # Enter moved the game on
grep -q 'STATE SAVED' "$D/b.txt"
grep -q 'F5' "$D/b.txt" && grep -q 'F9' "$D/b.txt" && grep -q 'p: pause' "$D/b.txt"
test -s "$D/libbet.state"
test "$(head -c 4 "$D/libbet.state")" = OGBS

# Leg 3: quit, relaunch, F9 returns to that exact moment.
printf 'wait LIBBET\nkey F9\nwait STATE LOADED\nscreen %s/d.txt\nkey q\nended\n' \
    "$D" |
    openloop play --size 160x80 -- "$BIN" "$D/libbet.gb"
head -72 "$D/d.txt" > "$D/d.pic"
cmp "$D/a.pic" "$D/d.pic" # back at the F5 moment, after a restart
grep -q 'STATE LOADED' "$D/d.txt"

# Leg 4: no state file -> NO STATE, the game simply goes on.
D2=/tmp/opencode/g3-m2-none
rm -rf "$D2"
mkdir -p "$D2"
cp roms/libbet.gb "$D2/libbet.gb"
printf 'wait LIBBET\nkey F9\nwait NO STATE\nsleep 1\nscreen %s/e.txt\nkey q\nended\n' \
    "$D2" |
    openloop play --size 160x80 -- "$BIN" "$D2/libbet.gb"
test ! -e "$D2/libbet.state"
grep -q 'NO STATE' "$D2/e.txt"

# Leg 5: --help lists F5, F9 and p (the status line leg is above).
H=$("$BIN" --help)
printf '%s\n' "$H" | grep -q 'F5'
printf '%s\n' "$H" | grep -q 'F9'
printf '%s\n' "$H" | grep -q 'p: pause'

echo "g3-m2: ok"