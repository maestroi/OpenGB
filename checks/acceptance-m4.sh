#!/bin/sh
# acceptance-m4.sh — ACCEPTANCE M4: mem_timing.
# Only what M4 adds: Blargg's mem_timing.gb reports "Passed all tests" as
# its last serial line (the ROM's own summary string; a failing run prints
# "Failed N tests." and per-test failure codes instead) and no line starts
# with "Failed". The timer/DMA/interrupt Mooneye suites are proven by the
# M4a/M4b items and re-run by the DONE gate, so they are not re-run here.
# mem_timing.gb is fetched from REFERENCES.md (no sha1 is recorded for it
# there).
# Exits 0 exactly when M4 is met.
set -eu
cd "$(dirname "$0")/.."

cargo build --release -p opengb
BIN=target/release/opengb

if [ ! -f test-roms/mem_timing.gb ]; then
    curl -fsSL -o test-roms/mem_timing.gb \
        https://raw.githubusercontent.com/retrio/gb-test-roms/master/mem_timing/mem_timing.gb \
        || { echo "m4: mem_timing.gb download failed"; exit 1; }
fi

out=$("$BIN" --headless --serial test-roms/mem_timing.gb)
printf '%s\n' "$out" | tail -1 | grep -qx 'Passed all tests' \
    || { echo "m4: mem_timing last line is not 'Passed all tests':"; printf '%s\n' "$out" | tail -3; exit 1; }
if printf '%s\n' "$out" | grep -q '^Failed'; then
    echo "m4: mem_timing reported a failure"; exit 1
fi

echo "m4: ok"
