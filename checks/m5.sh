#!/bin/sh
# m5.sh — ACCEPTANCE M5: cpu_instrs.gb (all 11 tests, MBC1) reports every test ok
# and ends "Passed all tests" (the ROM's own final string); each of the 11
# individual ROMs prints "Passed". Exits 0 exactly when M5 is met.
set -e
cd "$(dirname "$0")/.."

./checks/fetch-test-roms.sh >/dev/null

out=$(cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/cpu_instrs.gb)
printf '%s\n' "$out" | tail -1 | grep -qx 'Passed all tests' || {
    echo "m5: final line is not 'Passed all tests':"; printf '%s\n' "$out" | tail -3; exit 1; }
n=$(printf '%s\n' "$out" | grep -oE '[0-9]{2}:ok' | wc -l)
[ "$n" -ge 11 ] || { echo "m5: only $n 'NN:ok' markers, want >= 11"; exit 1; }
if printf '%s\n' "$out" | grep -q 'Failed'; then
    echo "m5: a test reported failure"; exit 1
fi

for f in test-roms/cpu_instrs/individual/*.gb; do
    o=$(cargo run -q -p gb-cli -- --headless --serial "$f")
    printf '%s\n' "$o" | grep -qx 'Passed' || { echo "m5: $f did not print 'Passed'"; exit 1; }
done

echo "m5: ok"
