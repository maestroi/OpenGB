#!/bin/sh
# acceptance-m7.sh — ACCEPTANCE M7: Tobu Tobu Girl playable. --info prints
# TOBU / MBC1+RAM+BATTERY / 256 KiB; a 1916-frame headless screenshot is
# pixel-identical to screenshot1.bmp from REFERENCES.md after png.py grey
# (1916 is the reference's phase: the title scene appears at ~1515 frames
# and its cat sprite drifts left ~1px per 4 frames; 600 frames is the logo)
# (that reference is 160x144 in the DMG colour palette, the headless
# screenshot is 0/85/170/255 grayscale — grey maps each colour to the
# nearest shade, independent png.py compare); three scripted terminal
# plays enter gameplay with identical sleeps (no direction key, Left,
# Right) and each direction's capture differs from the control and
# from each other; a headless run leaves a .sav whose size matches the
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

# Movement leg: three runs enter gameplay with identical sleeps. The
# control presses no direction key (auto-scroll only); the other two
# hold Left / Right after the pre capture (re-pressed every 0.2s, inside
# the 250ms key hold, for a total 1.1s, so the direction is still held
# at the post capture — a single tap expires and the auto-scroll
# reconverges the screen, making Left and Right captures identical).
# Each run uses a fresh copy of the ROM so no .sav leaks between runs.
# The post captures must differ cross-run (Left vs control, Right vs
# control, Left vs Right) and each direction's post must differ from
# its own pre capture, so auto-scroll alone cannot explain either.
move_run() {
    name=$1; key=$2
    d=/tmp/opencode/m7-move/$name
    mkdir -p "$d"
    cp roms/tobu.gb "$d/tobu.gb"
    rm -f "$d/tobu.sav"
    { printf 'sleep 32\nkey Enter\nsleep 2\nkey Enter\nsleep 2\nscreen %s/pre.txt\n' "$d"
      i=1
      while [ "$i" -le 5 ]; do
          if [ -n "$key" ]; then printf 'key %s\n' "$key"; fi
          printf 'sleep 0.2\n'
          i=$((i + 1))
      done
      printf 'sleep 0.1\nscreen %s/post.txt\nkey q\nended\n' "$d"
    } | openloop play --size 160x80 -- "$BIN" "$d/tobu.gb" >/dev/null
}
move_run ctl ""
move_run left Left
move_run right Right
cmp -s /tmp/opencode/m7-move/left/pre.txt /tmp/opencode/m7-move/left/post.txt \
    && { echo "m7: Left press changed nothing on screen"; exit 1; }
cmp -s /tmp/opencode/m7-move/right/pre.txt /tmp/opencode/m7-move/right/post.txt \
    && { echo "m7: Right press changed nothing on screen"; exit 1; }
cmp -s /tmp/opencode/m7-move/ctl/post.txt /tmp/opencode/m7-move/left/post.txt \
    && { echo "m7: Left capture matches the no-direction control"; exit 1; }
cmp -s /tmp/opencode/m7-move/ctl/post.txt /tmp/opencode/m7-move/right/post.txt \
    && { echo "m7: Right capture matches the no-direction control"; exit 1; }
cmp -s /tmp/opencode/m7-move/left/post.txt /tmp/opencode/m7-move/right/post.txt \
    && { echo "m7: Left and Right captures are identical"; exit 1; }
echo "m7: move ok"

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
