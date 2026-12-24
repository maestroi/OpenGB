#!/bin/sh
# run-mooneye.sh ROM... — run each Mooneye ROM headless with --serial and
# exit 0 exactly when every ROM's serial bytes are the Fibonacci pass
# protocol 3, 5, 8, 13, 21, 34 (REFERENCES.md: Mooneye README; a failure
# sends $42 six times). Builds the release binary first if it is missing.
# Assumes no ROM needs input: the acceptance/emulator-only ROMs halt after
# reporting, so the default frame count is enough.
set -u
cd "$(dirname "$0")/.."

[ "$#" -ge 1 ] || { echo "usage: $0 ROM..." >&2; exit 2; }
BIN="target/release/opengb"
if [ ! -x "$BIN" ]; then
    cargo build --release -p opengb >/dev/null || exit 1
fi

fail=0
for rom in "$@"; do
    if [ ! -f "$rom" ]; then
        echo "FAIL $rom (missing)"
        fail=1
        continue
    fi
    tmp=$(mktemp)
    if ! "$BIN" --headless --serial "$rom" >"$tmp" 2>/dev/null; then
        echo "FAIL $rom (non-zero exit)"
        fail=1
        rm -f "$tmp"
        continue
    fi
    if python3 - "$tmp" <<'PYEOF'
import sys
data = open(sys.argv[1], "rb").read()
sys.exit(0 if list(data) == [3, 5, 8, 13, 21, 34] else 1)
PYEOF
    then
        echo "PASS $rom"
    else
        echo "FAIL $rom (serial bytes: $(od -An -tu1 "$tmp" | tr -s ' '))"
        fail=1
    fi
    rm -f "$tmp"
done
exit "$fail"
