#!/bin/sh
# acceptance-m5.sh — ACCEPTANCE M5: battery saves survive restart. A
# battery ROM run --headless writes a raw .sav beside the ROM (size from
# header $0149: $02=8 KiB, $03=32 KiB); a wrong-size .sav gives exactly one
# warning line, a fresh run and no panic; a non-battery ROM writes no .sav.
# Renegade Rush (MBC5+RAM+BATTERY, $0149=$02) is fetched sha1-verified from
# REFERENCES.md; a header-patched dmg-acid2 ($03, $0149=$03) covers 32 KiB.
# Exits 0 exactly when M5 is met.
set -eu
cd "$(dirname "$0")/.."
BIN=target/release/opengb
cargo build --release -p opengb

grep -qx '*.sav' .gitignore || { echo "m5: .gitignore does not exclude *.sav"; exit 1; }

mkdir -p /tmp/opencode/m5 test-roms
if [ ! -f test-roms/RenegadeRush.gb ] || \
   ! printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - >/dev/null 2>&1; then
    curl -fsSL -o test-roms/RenegadeRush.gb \
        https://raw.githubusercontent.com/gbdev/database/master/entries/renegade-rush/RenegadeRush.gb \
        || { echo "m5: RenegadeRush download failed"; exit 1; }
    printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - >/dev/null \
        || { echo "m5: RenegadeRush sha1 mismatch"; exit 1; }
fi

# Renegade Rush: fresh headless run writes an 8192-byte .sav beside the ROM.
cp test-roms/RenegadeRush.gb /tmp/opencode/m5/renegade.gb
rm -f /tmp/opencode/m5/renegade.sav
"$BIN" --headless --frames 120 /tmp/opencode/m5/renegade.gb
[ -f /tmp/opencode/m5/renegade.sav ] || { echo "m5: no .sav written for battery ROM"; exit 1; }
[ "$(stat -c%s /tmp/opencode/m5/renegade.sav)" -eq 8192 ] \
    || { echo "m5: .sav size is not 8192 for \$0149=\$02"; exit 1; }

# Wrong-size .sav: one warning line, fresh run, no panic, exit 0.
head -c 100 /dev/zero > /tmp/opencode/m5/renegade.sav
if ! err=$("$BIN" --headless --frames 60 /tmp/opencode/m5/renegade.gb 2>&1 >/dev/null); then
    echo "m5: wrong-size .sav run exited non-zero"; exit 1
fi
printf '%s' "$err" | grep -qi panic && { echo "m5: panic on wrong-size .sav"; exit 1; }
[ "$(printf '%s\n' "$err" | grep -c .)" -eq 1 ] \
    || { echo "m5: wrong-size .sav gave $(printf '%s\n' "$err" | grep -c .) warning lines, want 1: $err"; exit 1; }
printf '%s' "$err" | grep -qi 'sav' || { echo "m5: warning does not mention the .sav: $err"; exit 1; }
[ "$(stat -c%s /tmp/opencode/m5/renegade.sav)" -eq 8192 ] \
    || { echo "m5: .sav not rewritten at 8192 after wrong-size load"; exit 1; }

# 32 KiB RAM ($0149=$03) via a header-patched MBC1+RAM+BATTERY ROM.
python3 - <<'EOF'
data = bytearray(open('roms/dmg-acid2.gb', 'rb').read())
data[0x147] = 0x03  # MBC1+RAM+BATTERY
data[0x149] = 0x03  # 32 KiB RAM
chk = 0
for b in data[0x134:0x14D]:
    chk = (chk - b - 1) & 0xFF
data[0x14D] = chk
open('/tmp/opencode/m5/batt32.gb', 'wb').write(data)
EOF
rm -f /tmp/opencode/m5/batt32.sav
"$BIN" --headless --frames 60 /tmp/opencode/m5/batt32.gb
[ "$(stat -c%s /tmp/opencode/m5/batt32.sav 2>/dev/null || echo 0)" -eq 32768 ] \
    || { echo "m5: .sav size is not 32768 for \$0149=\$03"; exit 1; }

# Non-battery ROM writes no .sav.
cp roms/dmg-acid2.gb /tmp/opencode/m5/plain.gb
rm -f /tmp/opencode/m5/plain.sav
"$BIN" --headless --frames 30 /tmp/opencode/m5/plain.gb
[ ! -e /tmp/opencode/m5/plain.sav ] || { echo "m5: non-battery ROM wrote a .sav"; exit 1; }

echo "m5: ok"
