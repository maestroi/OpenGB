#!/bin/sh
# acceptance-m8.sh — ACCEPTANCE M8: Renegade Rush playable. --info prints
# RENEGADERUSH / MBC5+RAM+BATTERY / 64 KiB; a 600-frame headless screenshot
# is pixel-identical to screenshots/title.png from REFERENCES.md after
# down2 (that reference is a 2x upscale, 320x288 in the DMG palette, of
# the native 160x144 grayscale frame — down2 halves it, requiring every
# 2x2 block uniform, and maps colours to the screenshot shades);
# a scripted terminal play starts a game and
# a key press changes the screen; a headless run leaves an 8192-byte .sav
# ($0149=$02). RenegadeRush.gb is fetched sha1-verified into git-ignored
# test-roms/. Exits 0 exactly when M8 is met.
set -eu
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID" /tmp/opencode

mkdir -p test-roms
if [ ! -f test-roms/RenegadeRush.gb ] || \
   ! printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - >/dev/null 2>&1; then
    curl -fsSL -o test-roms/RenegadeRush.gb \
        https://raw.githubusercontent.com/gbdev/database/master/entries/renegade-rush/RenegadeRush.gb \
        || { echo "m8: RenegadeRush download failed"; exit 1; }
    printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - >/dev/null \
        || { echo "m8: RenegadeRush sha1 mismatch"; exit 1; }
fi

cargo build --release -p opengb
BIN=target/release/opengb

"$BIN" --info test-roms/RenegadeRush.gb | grep -qx 'title: RENEGADERUSH' || { echo "m8: --info title is not RENEGADERUSH"; exit 1; }
"$BIN" --info test-roms/RenegadeRush.gb | grep -qx 'type: MBC5+RAM+BATTERY' || { echo "m8: --info type is not MBC5+RAM+BATTERY"; exit 1; }
"$BIN" --info test-roms/RenegadeRush.gb | grep -qx 'rom: 64 KiB' || { echo "m8: --info rom is not 64 KiB"; exit 1; }

curl -fsSL -o "$EVID/acceptance-m8.ref.png" \
    https://raw.githubusercontent.com/QuinnPainter/Renegade-Rush/main/screenshots/title.png
"$BIN" --headless --frames 600 --screenshot "$EVID/acceptance-m8.png" test-roms/RenegadeRush.gb
rm -f "$EVID/acceptance-m8.ref160.png"
python3 checks/png.py down2 "$EVID/acceptance-m8.ref.png" "$EVID/acceptance-m8.ref160.png" \
    || { echo "m8: screenshots/title.png is not a 2x upscale of a 160x144 frame"; exit 1; }
python3 checks/png.py cmp "$EVID/acceptance-m8.png" "$EVID/acceptance-m8.ref160.png" | grep -q '^identical' \
    || { echo "m8: screenshot differs from screenshots/title.png"; exit 1; }

printf 'wait RENEGADERUSH\nsleep 4\nkey Enter\nsleep 2\nscreen /tmp/opencode/m8.start.txt\nkey Right\nsleep 1\nscreen /tmp/opencode/m8.right.txt\nkey q\nended\n' \
    | openloop play --size 160x80 -- "$BIN" test-roms/RenegadeRush.gb >/dev/null
cmp -s /tmp/opencode/m8.start.txt /tmp/opencode/m8.right.txt \
    && { echo "m8: key press changed nothing on screen"; exit 1; }

mkdir -p /tmp/opencode/m8
cp test-roms/RenegadeRush.gb /tmp/opencode/m8/renegade.gb
rm -f /tmp/opencode/m8/renegade.sav
"$BIN" --headless --frames 120 /tmp/opencode/m8/renegade.gb
[ "$(stat -c%s /tmp/opencode/m8/renegade.sav 2>/dev/null || echo 0)" -eq 8192 ] \
    || { echo "m8: .sav missing or not 8192 bytes"; exit 1; }

echo "m8: ok"
