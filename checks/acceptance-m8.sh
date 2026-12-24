#!/bin/sh
# acceptance-m8.sh — ACCEPTANCE M8: Renegade Rush playable. --info prints
# RENEGADERUSH / MBC5+RAM+BATTERY / 64 KiB; a 600-frame headless screenshot
# is pixel-identical to screenshots/title.png from REFERENCES.md after
# down2 (that reference is a 2x upscale, 320x288 in the DMG palette, of
# the native 160x144 grayscale frame — down2 halves it, requiring every
# 2x2 block uniform, and maps colours to the screenshot shades);
# deterministic --input replay (not terminal sleeps) starts a game with
# two Start presses and holds Left/Right from frame 700, requiring a
# repeated control to be identical and every direction to differ from
# the control and from each other; a 6000-frame run writes score bytes
# into an 8192-byte .sav ($0149=$02) and the one-Start menu from that
# .sav differs from a fresh .sav (the menu draws the stored score).
# RenegadeRush.gb is fetched sha1-verified into git-ignored test-roms/.
# Exits 0 exactly when M8 is met.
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

mkdir -p /tmp/opencode/m8
cp test-roms/RenegadeRush.gb /tmp/opencode/m8/renegade.gb

shot() { # $1=input $2=out
    rm -f /tmp/opencode/m8/renegade.sav
    "$BIN" --headless --frames 900 --input "checks/$1" --screenshot "/tmp/opencode/m8/$2" /tmp/opencode/m8/renegade.gb
}
shot renegade-move-none.input ctl.png
shot renegade-move-none.input ctl2.png
shot renegade-move-left.input left.png
shot renegade-move-right.input right.png
python3 checks/png.py cmp /tmp/opencode/m8/ctl.png /tmp/opencode/m8/ctl2.png | grep -q '^identical' \
    || { echo "m8: control replay is not deterministic"; exit 1; }
for pair in "ctl.png left.png" "ctl.png right.png" "left.png right.png"; do
    set -- $pair
    python3 checks/png.py cmp "/tmp/opencode/m8/$1" "/tmp/opencode/m8/$2" | grep -q '^identical' \
        && { echo "m8: $2 does not differ from $1"; exit 1; }
done
echo "m8: move ok"

# Persistence: fresh init .sav vs a 6000-frame gameplay .sav, then the
# one-Start menu from the scored .sav must differ from a fresh .sav.
rm -f /tmp/opencode/m8/renegade.sav
"$BIN" --headless --frames 120 /tmp/opencode/m8/renegade.gb
cp /tmp/opencode/m8/renegade.sav /tmp/opencode/m8/fresh.sav
rm -f /tmp/opencode/m8/renegade.sav
"$BIN" --headless --frames 6000 --input checks/renegade-move-none.input /tmp/opencode/m8/renegade.gb
cp /tmp/opencode/m8/renegade.sav /tmp/opencode/m8/scored.sav
[ "$(stat -c%s /tmp/opencode/m8/scored.sav 2>/dev/null || echo 0)" -eq 8192 ] \
    || { echo "m8: .sav missing or not 8192 bytes"; exit 1; }
cmp -s /tmp/opencode/m8/fresh.sav /tmp/opencode/m8/scored.sav \
    && { echo "m8: gameplay wrote nothing to the .sav"; exit 1; }
rm -f /tmp/opencode/m8/renegade.sav
"$BIN" --headless --frames 900 --input checks/renegade-menu.input --screenshot /tmp/opencode/m8/fresh-menu.png /tmp/opencode/m8/renegade.gb
cp /tmp/opencode/m8/scored.sav /tmp/opencode/m8/renegade.sav
"$BIN" --headless --frames 900 --input checks/renegade-menu.input --screenshot /tmp/opencode/m8/saved-menu.png /tmp/opencode/m8/renegade.gb
python3 checks/png.py cmp /tmp/opencode/m8/saved-menu.png /tmp/opencode/m8/fresh-menu.png | grep -q '^identical' \
    && { echo "m8: saved score not shown on the menu after restart"; exit 1; }
echo "m8: save ok"

echo "m8: ok"
