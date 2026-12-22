#!/bin/sh
# acceptance-m7.sh — ACCEPTANCE M7: Tobu Tobu Girl playable. --info prints
# TOBU / MBC1+RAM+BATTERY / 256 KiB; a 1916-frame headless screenshot is
# pixel-identical to screenshot1.bmp from REFERENCES.md after png.py grey
# (1916 is the reference's phase: the title scene appears at ~1515 frames
# and its cat sprite drifts left ~1px per 4 frames; 600 frames is the logo)
# (that reference is 160x144 in the DMG colour palette, the headless
# screenshot is 0/85/170/255 grayscale — grey maps each colour to the
# nearest shade, independent png.py compare); a scripted terminal play starts the game and a Right press
# changes the screen; a headless run leaves a .sav whose size matches the
# header $0149 RAM-size code. roms/tobu.gb is fetched sha1-verified if absent.
# Exits 0 exactly when M7 is met.
set -eu
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID" /tmp/opencode

if [ ! -f roms/tobu.gb ] || \
   ! printf '%s  %s\n' '8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150' roms/tobu.gb | sha1sum -c - >/dev/null 2>&1; then
    curl -fsSL -o roms/tobu.gb \
        https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/tobu.gb \
        || { echo "m7: tobu.gb download failed"; exit 1; }
    printf '%s  %s\n' '8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150' roms/tobu.gb | sha1sum -c - >/dev/null \
        || { echo "m7: tobu.gb sha1 mismatch"; exit 1; }
fi

cargo build --release -p opengb
BIN=target/release/opengb

"$BIN" --info roms/tobu.gb | grep -qx 'title: TOBU' || { echo "m7: --info title is not TOBU"; exit 1; }
"$BIN" --info roms/tobu.gb | grep -qx 'type: MBC1+RAM+BATTERY' || { echo "m7: --info type is not MBC1+RAM+BATTERY"; exit 1; }
"$BIN" --info roms/tobu.gb | grep -qx 'rom: 256 KiB' || { echo "m7: --info rom is not 256 KiB"; exit 1; }

curl -fsSL -o /tmp/opencode/tobu-ref.bmp \
    https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/screenshot1.bmp
"$BIN" --headless --frames 1916 --screenshot "$EVID/acceptance-m7.png" roms/tobu.gb
python3 -c "from PIL import Image; Image.open('/tmp/opencode/tobu-ref.bmp').convert('RGB').save('$EVID/acceptance-m7.ref.png')"
rm -f "$EVID/acceptance-m7.ref-grey.png"
python3 checks/png.py grey "$EVID/acceptance-m7.ref.png" "$EVID/acceptance-m7.ref-grey.png" \
    || { echo "m7: screenshot1.bmp could not be converted to shades"; exit 1; }
python3 checks/png.py cmp "$EVID/acceptance-m7.png" "$EVID/acceptance-m7.ref-grey.png" | grep -q '^identical' \
    || { echo "m7: screenshot differs from screenshot1.bmp"; exit 1; }

printf 'sleep 32\nkey Enter\nsleep 2\nkey Enter\nsleep 2\nscreen /tmp/opencode/m7.start.txt\nkey Right\nsleep 1\nscreen /tmp/opencode/m7.right.txt\nkey q\nended\n' \
    | openloop play --size 160x80 -- "$BIN" roms/tobu.gb >/dev/null
cmp -s /tmp/opencode/m7.start.txt /tmp/opencode/m7.right.txt \
    && { echo "m7: Right press changed nothing on screen"; exit 1; }

# Battery save: a headless run leaves a .sav sized by header $0149.
mkdir -p /tmp/opencode/m7
cp roms/tobu.gb /tmp/opencode/m7/tobu.gb
rm -f /tmp/opencode/m7/tobu.sav
"$BIN" --headless --frames 120 /tmp/opencode/m7/tobu.gb
want=$(python3 -c "
d=open('/tmp/opencode/m7/tobu.gb','rb').read()
print({0x02:8192,0x03:32768,0x04:131072,0x05:65536}.get(d[0x149], -1))")
[ "$want" -gt 0 ] && [ "$(stat -c%s /tmp/opencode/m7/tobu.sav 2>/dev/null || echo 0)" -eq "$want" ] \
    || { echo "m7: .sav missing or not $want bytes for \$0149"; exit 1; }

echo "m7: ok"
