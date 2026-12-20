#!/bin/sh
# m6.sh — ACCEPTANCE M6: instr_timing.gb (TIMA/TMA/TAC) reports it passed over
# serial ("Passed", the ROM's own string). Exits 0 exactly when M6 is met.
set -e
cd "$(dirname "$0")/.."

./checks/fetch-test-roms.sh >/dev/null

out=$(cargo run -q -p gb-cli -- --headless --serial test-roms/instr_timing/instr_timing.gb)
printf '%s\n' "$out" | tail -1 | grep -qx 'Passed' || {
    echo "m6: final line is not 'Passed':"; printf '%s\n' "$out" | tail -3; exit 1; }
if printf '%s\n' "$out" | grep -q 'Failed'; then
    echo "m6: timing test reported failure"; exit 1
fi

echo "m6: ok"
