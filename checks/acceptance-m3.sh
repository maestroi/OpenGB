#!/bin/sh
# acceptance-m3.sh — ACCEPTANCE M3: MBC3 banking without a clock. The
# core's mbc3 unit tests (banking, RAM/clock-register select, latch,
# write-only clock registers) pass; --info names the MBC3 types for header
# types $0F/$10/$13; a headless run of an MBC3 ROM exits without panic.
# No MBC3 ROM is distributed with the Mooneye zip, so the ROMs here are
# header-patched copies of the committed roms/dmg-acid2.gb (its code does
# no banking, which is exactly what the name/no-panic legs need); banking
# behaviour itself is pinned by the gb-core mbc3 tests, not by these ROMs.
# Exits 0 exactly when M3 is met.
set -eu
cd "$(dirname "$0")/.."

cargo build --release -p opengb
BIN=target/release/opengb
cargo test -q -p gb-core --test mbc3

python3 - <<'EOF'
# Patch dmg-acid2's header: type $0147 and RAM size $0149, then recompute
# the header checksum (addr $0134..$014C, Pan Docs "The Cartridge Header").
base = bytearray(open('roms/dmg-acid2.gb', 'rb').read())
for typ, ram, name in [(0x0F, 0x03, 'mbc3-batt'), (0x10, 0x03, 'mbc3-ram'),
                       (0x13, 0x03, 'mbc3-batt2')]:
    data = bytearray(base)
    data[0x147] = typ
    data[0x149] = ram
    chk = 0
    for b in data[0x134:0x14D]:
        chk = (chk - b - 1) & 0xFF
    data[0x14D] = chk
    open(f'/tmp/opencode/{name}.gb', 'wb').write(data)
EOF

"$BIN" --info /tmp/opencode/mbc3-batt.gb | grep -qx 'type: MBC3+RAM+BATTERY' \
    || { echo "m3: \$0F not named MBC3+RAM+BATTERY"; exit 1; }
"$BIN" --info /tmp/opencode/mbc3-ram.gb | grep -qE '^type: MBC3\+RAM$' \
    || { echo "m3: \$10 not named MBC3+RAM"; exit 1; }
"$BIN" --info /tmp/opencode/mbc3-batt2.gb | grep -qx 'type: MBC3+RAM+BATTERY' \
    || { echo "m3: \$13 not named MBC3+RAM+BATTERY"; exit 1; }

if out=$("$BIN" --headless --frames 60 /tmp/opencode/mbc3-batt.gb 2>&1); then
    printf '%s' "$out" | grep -qi panic && { echo "m3: panic on MBC3 ROM"; exit 1; }
else
    echo "m3: headless run of MBC3 ROM exited non-zero: $out"; exit 1
fi
echo "m3: ok"
