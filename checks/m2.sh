#!/bin/sh
# m2.sh — ACCEPTANCE M2: --info reads cartridges (title, type, sizes, checksum
# validity); missing file, too-small file and unsupported type each print one
# line and exit 1, never panic. Exits 0 exactly when M2 is met.
set -e
cd "$(dirname "$0")/.."

GB() { cargo run -q -p opengb -- "$@"; }

info_has() { # rom title type
    out=$(GB --info "$1")
    printf '%s\n' "$out" | grep -q "$2" || { echo "m2: $1: title '$2' not printed"; exit 1; }
    printf '%s\n' "$out" | grep -q "$3" || { echo "m2: $1: type '$3' not printed"; exit 1; }
    printf '%s\n' "$out" | grep -qiE 'checksum.*ok' || { echo "m2: $1: checksum not reported ok"; exit 1; }
    printf '%s\n' "$out" | grep -qiE '(rom|ram).*(kib|kb|[0-9])' || { echo "m2: $1: sizes not printed"; exit 1; }
}

info_has roms/dmg-acid2.gb 'DMG-ACID2' 'ROM ONLY'
info_has roms/libbet.gb 'LIBBET' 'ROM ONLY'
./checks/fetch-test-roms.sh >/dev/null
info_has test-roms/cpu_instrs/cpu_instrs.gb 'CPU_INSTRS' 'MBC1'

bad() { # file — must print one line, exit 1, never panic
    if out=$(GB --info "$1" 2>&1); then
        echo "m2: $1 accepted (exit 0)"; exit 1
    fi
    [ "$(printf '%s\n' "$out" | wc -l)" -le 1 ] || { echo "m2: $1 printed more than one line: $out"; exit 1; }
    if printf '%s' "$out" | grep -qi panic; then
        echo "m2: panic on $1"; exit 1
    fi
}

bad /nonexistent-file.gb
mkdir -p test-roms
head -c 100 /dev/zero > test-roms/too-small.gb
bad test-roms/too-small.gb
python3 - <<'EOF'
data = bytearray(open('roms/dmg-acid2.gb', 'rb').read())
data[0x147] = 0x08  # ROM+RAM — not a type opengb supports (GOAL)
open('test-roms/unsupported-type.gb', 'wb').write(data)
EOF
bad test-roms/unsupported-type.gb

echo "m2: ok"
