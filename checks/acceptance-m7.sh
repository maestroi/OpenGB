#!/bin/sh
# acceptance-m7.sh — ACCEPTANCE M7: Tobu Tobu Girl playable. --info prints
# TOBU / MBC1+RAM+BATTERY / 256 KiB; a 1916-frame headless screenshot is
# pixel-identical to screenshot1.bmp from REFERENCES.md after png.py grey
# (1916 is the reference's phase: the title scene appears at ~1515 frames
# and its cat sprite drifts left ~1px per 4 frames; 600 frames is the logo)
# (that reference is 160x144 in the DMG colour palette, the headless
# screenshot is 0/85/170/255 grayscale — grey maps each colour to the
# nearest shade, independent png.py compare); three deterministic
# `--input` runs enter gameplay from the same frame (checks/tobu-move-*.input:
# Start at 1912 and 2032, then no direction / Left 0x20 / Right 0x10 held
# from 2200) and each direction's screenshot differs from the control
# and from each other; four `--input` dash pairs (checks/tobu-dash-*.input)
# diverge from their paired controls at frame 2200 by exactly the A bit
# and each dash differs from its control; four `--input` diagonal dash
# pairs (checks/tobu-dashdiag-*.input) likewise diverge at frame 2200
# by exactly the A bit and each dash differs from its control; a headless run leaves a .sav
# whose size matches the header $0149 RAM-size code. roms/tobu.gb is
# fetched sha1-verified if absent.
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

# Movement leg: three deterministic `--input` runs share the gameplay
# entry (Start at frames 1912 and 2032, checks/tobu-move-control.input)
# and diverge only at frame 2200 — no direction (auto-scroll control),
# Left (0x20) or Right (0x10) held through frame 2260. Sleep-based
# `openloop play` captures drift in phase, so even the control differed
# across runs and cross-run cmp could not isolate movement; the
# --input replay starts every run from the same frame, so Left vs
# control, Right vs control and Left vs Right must all differ for the
# direction itself to explain them. Each run uses a fresh ROM copy so
# no .sav leaks between runs, and a repeated control run must be
# identical, proving the replay (not drift) is what differs.
move_shoot() {
    name=$1; input=$2
    d=/tmp/opencode/m7-move/$name
    mkdir -p "$d"
    cp roms/tobu.gb "$d/tobu.gb"
    rm -f "$d/tobu.sav"
    "$BIN" --headless --frames 2260 --input "checks/$input" \
        --screenshot "$d/$name.png" "$d/tobu.gb"
}
move_shoot ctl tobu-move-control.input
move_shoot ctl2 tobu-move-control.input
move_shoot left tobu-move-left.input
move_shoot right tobu-move-right.input
python3 checks/png.py cmp /tmp/opencode/m7-move/ctl/ctl.png /tmp/opencode/m7-move/ctl2/ctl2.png | grep -q '^identical' \
    || { echo "m7: control replay is not deterministic"; exit 1; }
python3 checks/png.py cmp /tmp/opencode/m7-move/ctl/ctl.png /tmp/opencode/m7-move/left/left.png | grep -q '^identical' \
    && { echo "m7: Left capture matches the no-direction control"; exit 1; }
python3 checks/png.py cmp /tmp/opencode/m7-move/ctl/ctl.png /tmp/opencode/m7-move/right/right.png | grep -q '^identical' \
    && { echo "m7: Right capture matches the no-direction control"; exit 1; }
python3 checks/png.py cmp /tmp/opencode/m7-move/left/left.png /tmp/opencode/m7-move/right/right.png | grep -q '^identical' \
    && { echo "m7: Left and Right captures are identical"; exit 1; }
echo "m7: move ok"

# Dash leg (cardinal): four deterministic `--input` pairs share the
# gameplay entry (Start at frames 1912 and 2032) and diverge only at
# frame 2200 by exactly the A bit (0x01, Tobu's KEY_DASH, triggered on
# the press edge): Left 0x20 vs 0x21, Right 0x10 vs 0x11, Up 0x40 vs
# 0x41, Down 0x80 vs 0x81, held through frame 2260. Sleep-based
# `openloop play` captures drift in phase, so each dash is compared
# only against its paired control from the same frame; a repeated
# control run must be identical and every dash must differ from its
# control. Each run uses a fresh ROM copy so no .sav leaks between runs.
dash_shoot() {
    name=$1; input=$2
    d=/tmp/opencode/m7-dash/$name
    mkdir -p "$d"
    cp roms/tobu.gb "$d/tobu.gb"
    rm -f "$d/tobu.sav"
    "$BIN" --headless --frames 2260 --input "checks/$input" \
        --screenshot "$d/$name.png" "$d/tobu.gb"
}
dash_shoot left-ctl tobu-dash-left-control.input
dash_shoot left-ctl2 tobu-dash-left-control.input
dash_shoot left tobu-dash-left.input
dash_shoot right-ctl tobu-dash-right-control.input
dash_shoot right tobu-dash-right.input
dash_shoot up-ctl tobu-dash-up-control.input
dash_shoot up tobu-dash-up.input
dash_shoot down-ctl tobu-dash-down-control.input
dash_shoot down tobu-dash-down.input
python3 checks/png.py cmp /tmp/opencode/m7-dash/left-ctl/left-ctl.png /tmp/opencode/m7-dash/left-ctl2/left-ctl2.png | grep -q '^identical' \
    || { echo "m7: dash control replay is not deterministic"; exit 1; }
for pair in "left-ctl left" "right-ctl right" "up-ctl up" "down-ctl down"; do
    set -- $pair
    python3 checks/png.py cmp "/tmp/opencode/m7-dash/$1/$1.png" "/tmp/opencode/m7-dash/$2/$2.png" | grep -q '^identical' \
        && { echo "m7: $2 dash capture matches its $1 control"; exit 1; }
done
echo "m7: dash-cardinal ok"

# Dash leg (diagonal): four deterministic `--input` pairs share the
# gameplay entry (Start at frames 1912 and 2032) and diverge only at
# frame 2200 by exactly the A bit (0x01, Tobu's KEY_DASH, triggered on
# the press edge): Up+Left 0x60 vs 0x61, Up+Right 0x50 vs 0x51,
# Down+Left 0xA0 vs 0xA1, Down+Right 0x90 vs 0x91, held through frame
# 2260. Same method as the cardinal leg (not `openloop play` sleeps):
# each dash is compared only against its paired control from the same
# frame, a repeated control run must be identical, and every dash must
# differ from its control. Each run uses a fresh ROM copy so no .sav
# leaks between runs.
dashdiag_shoot() {
    name=$1; input=$2
    d=/tmp/opencode/m7-dashdiag/$name
    mkdir -p "$d"
    cp roms/tobu.gb "$d/tobu.gb"
    rm -f "$d/tobu.sav"
    "$BIN" --headless --frames 2260 --input "checks/$input" \
        --screenshot "$d/$name.png" "$d/tobu.gb"
}
dashdiag_shoot up-left-ctl tobu-dashdiag-up-left-control.input
dashdiag_shoot up-left-ctl2 tobu-dashdiag-up-left-control.input
dashdiag_shoot up-left tobu-dashdiag-up-left.input
dashdiag_shoot up-right-ctl tobu-dashdiag-up-right-control.input
dashdiag_shoot up-right tobu-dashdiag-up-right.input
dashdiag_shoot down-left-ctl tobu-dashdiag-down-left-control.input
dashdiag_shoot down-left tobu-dashdiag-down-left.input
dashdiag_shoot down-right-ctl tobu-dashdiag-down-right-control.input
dashdiag_shoot down-right tobu-dashdiag-down-right.input
python3 checks/png.py cmp /tmp/opencode/m7-dashdiag/up-left-ctl/up-left-ctl.png /tmp/opencode/m7-dashdiag/up-left-ctl2/up-left-ctl2.png | grep -q '^identical' \
    || { echo "m7: dash-diagonal control replay is not deterministic"; exit 1; }
for pair in "up-left-ctl up-left" "up-right-ctl up-right" "down-left-ctl down-left" "down-right-ctl down-right"; do
    set -- $pair
    python3 checks/png.py cmp "/tmp/opencode/m7-dashdiag/$1/$1.png" "/tmp/opencode/m7-dashdiag/$2/$2.png" | grep -q '^identical' \
        && { echo "m7: $2 dash capture matches its $1 control"; exit 1; }
done
echo "m7: dash-diagonal ok"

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
