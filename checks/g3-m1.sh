#!/bin/sh
# g3-m1.sh — goal 3 M1: headless state is exact (GOAL outcome 1).
# For tobu, libbet and RenegadeRush: a 300-frame `--save-state` run
# continued in a new process by `--load-state --frames 300` must end with
# the same `--screenshot`, the same `--dump-state` report and the same
# `--log` lines for frames 300-600 as one 600-frame run. libbet and
# RenegadeRush prove the PNG/dump equalities; all three prove the --log
# equality (tobu's PNG/--dump-state/.sav equality stays pinned by the
# `save-state` CHECKS bullet and opengb/tests/save_state.rs — not re-run
# here). Each leg runs in its own directory with a fresh ROM copy, so a
# `.sav` never leaks from one leg into the next (a loaded battery RAM
# changes the game). Ground truth is the whole-run relation computed by
# the same binary in this run — never a recorded golden.
# RenegadeRush.gb is fetched sha1-verified into git-ignored test-roms/.
# Exits 0 exactly when M1 is met.
set -eu
cd "$(dirname "$0")/.."
cargo build -q -p opengb
BIN=target/debug/opengb
D=/tmp/opencode/g3-m1
rm -rf "$D"; mkdir -p "$D"

mkdir -p test-roms
if [ ! -f test-roms/RenegadeRush.gb ] || \
   ! printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - >/dev/null 2>&1; then
    curl -fsSL -o test-roms/RenegadeRush.gb \
        https://raw.githubusercontent.com/gbdev/database/master/entries/renegade-rush/RenegadeRush.gb \
        || { echo "g3-m1: RenegadeRush download failed"; exit 1; }
    printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - >/dev/null \
        || { echo "g3-m1: RenegadeRush sha1 mismatch"; exit 1; }
fi

# legs ROM_SRC ROM_NAME picture(1)/log-only(0)
legs() {
    src=$1; name=$2; pic=$3
    rm -rf "$D/w" "$D/h" "$D/s"; mkdir -p "$D/w" "$D/h" "$D/s"
    cp "$src" "$D/w/$name.gb"; cp "$src" "$D/h/$name.gb"; cp "$src" "$D/s/$name.gb"
    if [ "$pic" = 1 ]; then
        "$BIN" --headless --frames 600 --screenshot "$D/w/w.png" --dump-state "$D/w/w.dmp" --log "$D/w/w.log" "$D/w/$name.gb"
        "$BIN" --headless --frames 300 --save-state "$D/h/s.state" --log "$D/h/h.log" "$D/h/$name.gb"
        "$BIN" --headless --frames 300 --load-state "$D/h/s.state" --screenshot "$D/s/s.png" --dump-state "$D/s/s.dmp" --log "$D/s/s2.log" "$D/s/$name.gb"
        cmp -s "$D/w/w.png" "$D/s/s.png" || { echo "g3-m1: $name split screenshot differs from whole"; exit 1; }
        cmp -s "$D/w/w.dmp" "$D/s/s.dmp" || { echo "g3-m1: $name split --dump-state differs from whole"; exit 1; }
    else
        "$BIN" --headless --frames 600 --log "$D/w/w.log" "$D/w/$name.gb"
        "$BIN" --headless --frames 300 --save-state "$D/h/s.state" --log "$D/h/h.log" "$D/h/$name.gb"
        "$BIN" --headless --frames 300 --load-state "$D/h/s.state" --log "$D/s/s2.log" "$D/s/$name.gb"
    fi
    # The whole run's log minus its first 300 frames' lines must equal the
    # continuation's log (frame numbers and input count from the loaded
    # moment; a frame is a fixed cycle count, so the boundary aligns).
    n=$(wc -l < "$D/h/h.log")
    tail -n +"$((n + 1))" "$D/w/w.log" | cmp -s - "$D/s/s2.log" \
        || { echo "g3-m1: $name split --log lines for frames 300-600 differ from whole"; exit 1; }
    echo "g3-m1: $name split==whole ok"
}

legs roms/tobu.gb tobu 0
legs roms/libbet.gb libbet 1
legs test-roms/RenegadeRush.gb RenegadeRush 1
echo "g3-m1: ok"