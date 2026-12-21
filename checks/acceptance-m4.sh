#!/bin/sh
# acceptance-m4.sh — ACCEPTANCE M4: timer / DMA / interrupt timing.
# Blargg's mem_timing.gb reports "Passed all tests" as its last serial line
# (the ROM's own summary string; a failing run prints "Failed N tests." and
# per-test failure codes instead) and all acceptance/timer/ Mooneye ROMs
# plus the listed oam_dma/interrupts ROMs pass the Fibonacci protocol.
# mem_timing.gb is fetched from REFERENCES.md (no sha1 is recorded for it
# there); Mooneye via checks/fetch-mooneye.sh.
# Exits 0 exactly when M4 is met.
set -eu
cd "$(dirname "$0")/.."

cargo build --release -p opengb
BIN=target/release/opengb
./checks/fetch-mooneye.sh

if [ ! -f test-roms/mem_timing.gb ]; then
    curl -fsSL -o test-roms/mem_timing.gb \
        https://raw.githubusercontent.com/retrio/gb-test-roms/master/mem_timing/mem_timing.gb \
        || { echo "m4: mem_timing.gb download failed"; exit 1; }
fi

out=$("$BIN" --headless --serial test-roms/mem_timing.gb)
printf '%s\n' "$out" | tail -1 | grep -qx 'Passed all tests' \
    || { echo "m4: mem_timing last line is not 'Passed all tests':"; printf '%s\n' "$out" | tail -3; exit 1; }
if printf '%s\n' "$out" | grep -q '^Failed'; then
    echo "m4: mem_timing reported a failure"; exit 1
fi

./checks/run-mooneye.sh test-roms/mooneye/acceptance/timer/*.gb
./checks/run-mooneye.sh \
    test-roms/mooneye/acceptance/oam_dma/basic.gb \
    test-roms/mooneye/acceptance/oam_dma/reg_read.gb \
    test-roms/mooneye/acceptance/oam_dma/sources-GS.gb \
    test-roms/mooneye/acceptance/interrupts/ie_push.gb \
    test-roms/mooneye/acceptance/if_ie_registers.gb \
    test-roms/mooneye/acceptance/intr_timing.gb \
    test-roms/mooneye/acceptance/ei_sequence.gb \
    test-roms/mooneye/acceptance/ei_timing.gb \
    test-roms/mooneye/acceptance/di_timing-GS.gb \
    test-roms/mooneye/acceptance/halt_ime0_ei.gb \
    test-roms/mooneye/acceptance/halt_ime1_timing.gb \
    test-roms/mooneye/acceptance/rapid_di_ei.gb \
    test-roms/mooneye/acceptance/div_timing.gb \
    test-roms/mooneye/acceptance/boot_regs-dmgABC.gb
echo "m4: ok"
