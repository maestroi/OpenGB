#!/bin/sh
# g3-m4b.sh — goal 3 M4b: CGB double speed + interrupt timing. Blargg's
# interrupt_time.gb (REQUIRE_CGB) measures the timer/interrupt path at both
# speeds: it prints the CPU speed (0=normal, 1=double, via the APU's NR52
# channel-status bit) and the interrupt-handling cycle count, then checks its
# own output with check_crc $C86CC74D — the ROM is the ground truth. A pass is
# the console showing the hardware's four lines ("00 00 00 / 00 08 0D /
# 01 00 00 / 01 08 0D" — the speed column proves both speeds ran) followed by
# "Passed", with the CPU parked in post_exit holding A=0 (tests_passed; a
# failed run holds A=1). The ROM is fetched per REFERENCES.md into the
# git-ignored test-roms/ (sha1-checked, never committed); the state file is
# read back independently (raw console text + tools/stateinfo), not from the
# run's own output.
set -eu
cd "$(dirname "$0")/.."
cargo build -q -p opengb
BIN=./target/debug/opengb
ROM=test-roms/interrupt_time/interrupt_time.gb
ROM_SHA1=bb081fc1448262eecda3a965d899361fcf984fad
if [ ! -f "$ROM" ]; then
    curl -fsSL -o "$ROM" \
        https://raw.githubusercontent.com/retrio/gb-test-roms/master/interrupt_time/interrupt_time.gb
fi
echo "$ROM_SHA1  $ROM" | sha1sum -c --status ||
    { echo "g3-m4b: $ROM sha1 mismatch"; exit 1; }

D=/tmp/opencode/g3-m4b
rm -rf "$D"
mkdir -p "$D"
"$BIN" --headless --frames 64 --save-state "$D/run.state" "$ROM"

# The console verdict: the hardware's four printed lines, then "Passed".
python3 - "$D/run.state" <<'EOF' || exit 1
import re, sys
data = open(sys.argv[1], 'rb').read()
i = data.find(b'interrupt time')
if i < 0:
    sys.exit("no console output in the state")
pat = re.compile(
    rb'interrupt time'
    rb' *00 00 00 *00 08 0D *01 00 00 *01 08 0D *Passed')
if not pat.search(data[i:i + 400]):
    sys.exit("console does not show the hardware pass output")
EOF

# The exit path: tests_passed parks the CPU in post_exit with A=0.
python3 tools/stateinfo/stateinfo.py "$D/run.state" |
    grep -q '^cpu\.a = 0 ' ||
    { echo "g3-m4b: run did not end in tests_passed (A=0)"; exit 1; }

echo "g3-m4b: ok"