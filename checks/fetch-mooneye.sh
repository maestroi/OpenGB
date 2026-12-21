#!/bin/sh
# fetch-mooneye.sh — download the prebuilt Mooneye test-suite zip from its
# REFERENCES.md URL into the git-ignored test-roms/mooneye/, sha1-verified
# against the hash recorded in REFERENCES.md, unpacked so that
# test-roms/mooneye/acceptance/… and test-roms/mooneye/emulator-only/… exist
# directly (the zip ships one top-level folder, which is flattened).
# Idempotent: exits 0 without downloading when the unpacked tree is present.
set -eu
cd "$(dirname "$0")/.."

URL="https://gekkio.fi/files/mooneye-test-suite/mts-20260714-0944-31510e1/mts-20260714-0944-31510e1.zip"
SHA1="768e70e097b0f34a0fbde12bb46bcf58365696fb"
ZIP="test-roms/mooneye.zip"
DEST="test-roms/mooneye"

if [ -f "$DEST/acceptance/timer/tim00.gb" ] && [ -f "$DEST/emulator-only/mbc5/rom_1Mb.gb" ]; then
    echo "mooneye: already unpacked at $DEST"
    exit 0
fi

mkdir -p test-roms
echo "fetching $URL"
curl -fsSL -o "$ZIP.tmp" "$URL" || { echo "mooneye: download failed ($URL)"; rm -f "$ZIP.tmp"; exit 1; }
got=$(sha1sum "$ZIP.tmp" | cut -d' ' -f1)
if [ "$got" != "$SHA1" ]; then
    echo "mooneye: SHA1 MISMATCH (want $SHA1, got $got)"
    rm -f "$ZIP.tmp"
    exit 1
fi
mv "$ZIP.tmp" "$ZIP"

rm -rf test-roms/.mooneye-tmp "$DEST"
mkdir -p test-roms/.mooneye-tmp
unzip -q "$ZIP" -d test-roms/.mooneye-tmp || { echo "mooneye: unzip failed"; exit 1; }
# Flatten the single top-level folder shipped in the zip, if any.
top=$(find test-roms/.mooneye-tmp -mindepth 1 -maxdepth 1 -type d | head -n 1)
if [ -n "$top" ] && [ ! -f "test-roms/.mooneye-tmp/acceptance/timer/tim00.gb" ]; then
    mkdir -p "$DEST"
    cp -r "$top"/. "$DEST"/
else
    mv test-roms/.mooneye-tmp "$DEST"
fi
rm -rf test-roms/.mooneye-tmp
test -f "$DEST/acceptance/timer/tim00.gb" || { echo "mooneye: unpacked tree missing acceptance/timer/tim00.gb"; exit 1; }
test -f "$DEST/emulator-only/mbc5/rom_1Mb.gb" || { echo "mooneye: unpacked tree missing emulator-only/mbc5/rom_1Mb.gb"; exit 1; }
echo "mooneye: fetched and sha1-verified into $DEST/"
exit 0
