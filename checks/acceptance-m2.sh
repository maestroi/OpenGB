#!/bin/sh
# acceptance-m2.sh — ACCEPTANCE M2: MBC1 and MBC5 banking. Every
# emulator-only/mbc1/ ROM except multicart_rom_8Mb and every
# emulator-only/mbc5/ ROM passes headless --serial with the Fibonacci pass
# protocol (via checks/run-mooneye.sh), and --info names the MBC5 types.
# The Mooneye zip is fetched (sha1-verified) from REFERENCES.md.
# Exits 0 exactly when M2 is met.
set -eu
cd "$(dirname "$0")/.."

cargo build --release -p opengb
BIN=target/release/opengb
./checks/fetch-mooneye.sh

# --info names MBC5 (rom_1Mb.gb is type $19 in the Mooneye suite).
"$BIN" --info test-roms/mooneye/emulator-only/mbc5/rom_1Mb.gb | grep -qx 'type: MBC5' \
    || { echo "m2: --info does not print 'type: MBC5'"; exit 1; }

fail=0
for rom in test-roms/mooneye/emulator-only/mbc1/*.gb; do
    case "$rom" in
        *multicart_rom_8Mb*) echo "SKIP $rom (excluded by GOAL)"; continue ;;
    esac
    ./checks/run-mooneye.sh "$rom" || fail=1
done
for rom in test-roms/mooneye/emulator-only/mbc5/*.gb; do
    ./checks/run-mooneye.sh "$rom" || fail=1
done
[ "$fail" -eq 0 ] || { echo "m2: some MBC1/MBC5 ROM failed"; exit 1; }
echo "m2: ok"
