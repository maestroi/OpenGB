#!/bin/sh
# g3-m3.sh — goal 3 M3: bad states are refused politely (GOAL outcome 3).
# A state of another game, a cut-off file, changed bytes and a foreign
# format version each give one line saying what is wrong; with --load-state
# the exit code is 1; never a panic. In-game (terminal F9) the game simply
# goes on: the refused load restores the machine, so the picture stands
# still (libbet's title is static from ~f110) and the process runs on.
# Ground truth is the refusal itself (one stderr line + rc 1 + no panic)
# and the untouched picture — never a recorded golden. The control leg
# (the untouched state loads) proves the refusals discriminate.
# `headless` as $1 skips the in-game leg (it needs a terminal; CI runs
# GOAL outcome 3's headless refusals only).
set -eu
cd "$(dirname "$0")/.."
cargo build -q -p opengb
BIN=./target/debug/opengb
D=/tmp/opencode/g3-m3
rm -rf "$D"
mkdir -p "$D"

# A valid tobu state, the file every bad input below is derived from.
cp roms/tobu.gb "$D/tobu.gb"
"$BIN" --headless --frames 300 --save-state "$D/s.state" "$D/tobu.gb"

# Control: the untouched state loads (rc 0) — the refusals discriminate.
"$BIN" --headless --frames 10 --load-state "$D/s.state" "$D/tobu.gb" >/dev/null 2>&1 ||
    { echo "g3-m3: control load of a valid state failed"; exit 1; }

# refused LABEL EXPECTED args... — one stderr line saying EXPECTED, rc 1,
# never a panic.
refused() {
    label=$1; expected=$2; shift 2
    set +e
    err=$("$BIN" "$@" 2>&1 >/dev/null)
    rc=$?
    set -e
    [ "$rc" = 1 ] || { echo "g3-m3: $label: exit code $rc, want 1"; exit 1; }
    case "$err" in *panicked*) echo "g3-m3: $label: panicked: $err"; exit 1;; esac
    lines=$(printf '%s\n' "$err" | grep -c . || true)
    [ "$lines" = 1 ] || { echo "g3-m3: $label: $lines lines, want 1: $err"; exit 1; }
    printf '%s\n' "$err" | grep -q -- "$expected" ||
        { echo "g3-m3: $label: no '$expected' line: $err"; exit 1; }
    echo "g3-m3: $label refused: $err"
}

# 1. a state of another game.
cp roms/libbet.gb "$D/libbet.gb"
refused "another game" "another game" \
    --headless --frames 10 --load-state "$D/s.state" "$D/libbet.gb"

# 2. a cut-off file (half of a valid state).
cp "$D/s.state" "$D/cut.state"
n=$(wc -c < "$D/s.state")
head -c $((n / 2)) "$D/s.state" > "$D/cut.state"
refused "cut-off" "cut off" \
    --headless --frames 10 --load-state "$D/cut.state" "$D/tobu.gb"

# 3. changed bytes (one payload byte flipped mid-file).
flip() { # FILE — flip the middle byte
    n=$(wc -c < "$1"); mid=$((n / 2))
    b=$(dd if="$1" bs=1 skip="$mid" count=1 2>/dev/null | od -An -tu1 | tr -d ' ')
    printf "\\$(printf '%03o' $((b ^ 255)))" |
        dd of="$1" bs=1 seek="$mid" conv=notrunc 2>/dev/null
}
cp "$D/s.state" "$D/mod.state"
flip "$D/mod.state"
refused "changed bytes" "damaged" \
    --headless --frames 10 --load-state "$D/mod.state" "$D/tobu.gb"

# 4. a foreign format version (999, little-endian, in the version field).
cp "$D/s.state" "$D/ver.state"
printf '\347\003' | dd of="$D/ver.state" bs=1 seek=4 conv=notrunc 2>/dev/null
refused "foreign version" "version" \
    --headless --frames 10 --load-state "$D/ver.state" "$D/tobu.gb"

# In-game: F9 on a changed-bytes state — the notice says what is wrong,
# the picture stands still (nothing half-loaded), the game goes on and
# quits cleanly.
if [ "${1:-}" != "headless" ]; then
mkdir -p "$D/play"
cp roms/libbet.gb "$D/play/libbet.gb"
"$BIN" --headless --frames 300 --save-state "$D/play/libbet.state" "$D/play/libbet.gb"
flip "$D/play/libbet.state"
printf 'wait LIBBET\nsleep 3\nscreen %s/a.txt\nkey F9\nwait STATE REFUSED\nscreen %s/b.txt\nkey q\nended\n' \
    "$D" "$D" |
    openloop play --size 160x80 -- "$BIN" "$D/play/libbet.gb"
head -72 "$D/a.txt" > "$D/a.pic"
head -72 "$D/b.txt" > "$D/b.pic"
cmp "$D/a.pic" "$D/b.pic" # the refused load changed nothing on screen
grep -q 'STATE REFUSED' "$D/b.txt"
grep -q 'damaged' "$D/b.txt"
fi

echo "g3-m3: ok"