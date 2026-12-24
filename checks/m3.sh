#!/bin/sh
# m3.sh — ACCEPTANCE M3: headless run of dmg-acid2 gives a picture pixel-identical
# to reference-dmg.png, in the four DMG shades only. Exits 0 exactly when M3 is met.
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

./checks/fetch-test-roms.sh >/dev/null
cp test-roms/reference-dmg.png "$EVID/m3.ref.png"

# dmg-acid2's README states no frame count; the picture is static once drawn.
# 600 frames (~10 s) is generous — tune here if M3 proves otherwise.
cargo run -q -p opengb -- --headless --frames 600 --screenshot "$EVID/m3.png" roms/dmg-acid2.gb

python3 checks/png.py cmp "$EVID/m3.png" "$EVID/m3.ref.png"

python3 checks/png.py shades "$EVID/m3.png" | grep -v '^shades:' | cut -d' ' -f1 | sort > "$EVID/m3.shades"
printf '%s\n' '#000000' '#555555' '#AAAAAA' '#FFFFFF' | sort > "$EVID/m3.shades.want"
cmp "$EVID/m3.shades" "$EVID/m3.shades.want"

echo "m3: ok"
