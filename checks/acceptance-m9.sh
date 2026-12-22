#!/bin/sh
# acceptance-m9.sh — ACCEPTANCE M9: errors and legacy regressions. An
# unsupported cartridge type, a missing file and a too-small file each
# give one line, exit 1, never a panic. Still passing: cpu_instrs ends
# "Passed all tests", instr_timing ends "Passed", Gameboy Doctor --log
# matches for every individual cpu_instrs ROM, dmg-acid2 is identical to
# reference-dmg.png. ROMs are fetched (sha1-verified) from REFERENCES.md.
# Exits 0 exactly when M9 is met.
set -eu
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

cargo build --release -p opengb
BIN=target/release/opengb
./checks/fetch-test-roms.sh >/dev/null

bad() { # file — one line on stderr/stdout, exit 1, never a panic
    if out=$("$BIN" --info "$1" 2>&1); then
        echo "m9: $1 was accepted (exit 0)"; exit 1
    fi
    [ "$(printf '%s\n' "$out" | grep -c .)" -eq 1 ] \
        || { echo "m9: $1 printed more than one line: $out"; exit 1; }
    if printf '%s' "$out" | grep -qi panic; then echo "m9: panic on $1"; exit 1; fi
}
python3 - <<'EOF'
data = bytearray(open('roms/dmg-acid2.gb', 'rb').read())
data[0x147] = 0x08  # ROM+RAM: not a supported type (GOAL)
open('test-roms/unsupported-type.gb', 'wb').write(data)
open('test-roms/too-small.gb', 'wb').write(b'\0' * 100)
EOF
bad /nonexistent-file.gb
bad test-roms/too-small.gb
bad test-roms/unsupported-type.gb

out=$("$BIN" --headless --serial test-roms/cpu_instrs/cpu_instrs.gb)
printf '%s\n' "$out" | tail -1 | grep -qx 'Passed all tests' \
    || { echo "m9: cpu_instrs last line is not 'Passed all tests'"; exit 1; }
[ "$(printf '%s\n' "$out" | grep -oE '[0-9]{2}:ok' | wc -l)" -ge 11 ] \
    || { echo "m9: cpu_instrs reported fewer than 11 ok markers"; exit 1; }
printf '%s\n' "$out" | grep -q 'Failed' && { echo "m9: cpu_instrs reported a failure"; exit 1; }

out=$("$BIN" --headless --serial test-roms/instr_timing/instr_timing.gb)
printf '%s\n' "$out" | tail -1 | grep -qx 'Passed' \
    || { echo "m9: instr_timing last line is not 'Passed'"; exit 1; }
printf '%s\n' "$out" | grep -q 'Failed' && { echo "m9: instr_timing reported a failure"; exit 1; }

if [ ! -d test-roms/gameboy-doctor ]; then
    git clone -q https://github.com/robert/gameboy-doctor test-roms/gameboy-doctor
fi
GD=test-roms/gameboy-doctor/gameboy-doctor
i=0
for f in test-roms/cpu_instrs/individual/*.gb; do
    i=$((i + 1))
    "$BIN" --headless --log "$EVID/acceptance-m9.log" "$f" >/dev/null
    python3 "$GD" "$EVID/acceptance-m9.log" cpu_instrs "$i" > "$EVID/acceptance-m9.txt" 2>&1 \
        || { echo "m9: gameboy-doctor errored on test $i ($f)"; exit 1; }
    grep -q 'SUCCESS' "$EVID/acceptance-m9.txt" \
        || { echo "m9: log does not match gameboy-doctor on test $i ($f)"; exit 1; }
done

"$BIN" --headless --frames 600 --screenshot "$EVID/acceptance-m9.png" roms/dmg-acid2.gb
python3 checks/png.py cmp "$EVID/acceptance-m9.png" test-roms/reference-dmg.png | grep -q '^identical' \
    || { echo "m9: dmg-acid2 screenshot differs from reference-dmg.png"; exit 1; }

echo "m9: ok"
