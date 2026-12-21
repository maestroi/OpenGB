#!/bin/sh
# acceptance-m1.sh — ACCEPTANCE M1: the renamed `opengb` terminal play.
# `--version` prints the manifest version under the `opengb` name; headless
# dmg-acid2 at 600 frames is pixel-identical to reference-dmg.png (read back
# by checks/png.py, Pillow — never by opengb's own PNG writer); a scripted
# terminal play of libbet.gb shows its title and quits with `q`.
# Exits 0 exactly when M1 is met.
set -eu
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID" /tmp/opencode

cargo build --release -p opengb
BIN=target/release/opengb

v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1)
test -n "$v" || { echo "m1: no version in Cargo.toml"; exit 1; }
"$BIN" --version | grep -q "^opengb $v" || { echo "m1: --version does not print 'opengb $v'"; exit 1; }

./checks/fetch-test-roms.sh >/dev/null
"$BIN" --headless --frames 600 --screenshot "$EVID/acceptance-m1.png" roms/dmg-acid2.gb
cp test-roms/reference-dmg.png "$EVID/acceptance-m1.ref.png"
python3 checks/png.py cmp "$EVID/acceptance-m1.png" "$EVID/acceptance-m1.ref.png" | grep -q '^identical' \
    || { echo "m1: dmg-acid2 screenshot differs from reference-dmg.png"; exit 1; }

printf 'wait LIBBET\nsleep 2\nscreen /tmp/opencode/acceptance-m1.txt\nkey q\nended\n' \
    | openloop play --size 160x80 -- "$BIN" roms/libbet.gb >/dev/null
grep -q LIBBET /tmp/opencode/acceptance-m1.txt || { echo "m1: terminal play showed no LIBBET"; exit 1; }

echo "m1: ok"
