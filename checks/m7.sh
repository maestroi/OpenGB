#!/bin/sh
# m7.sh — ACCEPTANCE M7: --log output matches Gameboy Doctor for every individual
# cpu_instrs ROM (doctor compares line-by-line against its truth logs and must
# report SUCCESS for each of the 11). Exits 0 exactly when M7 is met.
set -e
cd "$(dirname "$0")/.."
EVID="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVID"

./checks/fetch-test-roms.sh >/dev/null

# gameboy-doctor (MIT) lives in the git-ignored test-roms/; it is Python — clone only.
if [ ! -d test-roms/gameboy-doctor ]; then
    git clone -q https://github.com/robert/gameboy-doctor test-roms/gameboy-doctor
fi
GD=test-roms/gameboy-doctor/gameboy-doctor

i=0
for f in test-roms/cpu_instrs/individual/*.gb; do
    i=$((i + 1))
    cargo run -q -p gb-cli -- --headless --log "$EVID/m7.log" "$f" >/dev/null
    if ! python3 "$GD" "$EVID/m7.log" cpu_instrs "$i" > "$EVID/m7.txt" 2>&1; then
        echo "m7: gameboy-doctor errored on test $i ($f):"; tail -5 "$EVID/m7.txt"; exit 1
    fi
    if ! grep -q 'SUCCESS' "$EVID/m7.txt"; then
        echo "m7: log does not match gameboy-doctor on test $i ($f):"; tail -5 "$EVID/m7.txt"; exit 1
    fi
    echo "test $i: $(tail -1 "$EVID/m7.txt")"
done

echo "m7: ok ($i logs matched gameboy-doctor)"
