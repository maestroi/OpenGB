#!/bin/sh
# m1.sh — ACCEPTANCE M1: cargo workspace (gb-core + opengb) exists and builds;
# the verify.sh gate passes. Exits 0 exactly when M1 is met.
set -e
cd "$(dirname "$0")/.."

test -f Cargo.toml || { echo "m1: no Cargo.toml"; exit 1; }
grep -q 'gb-core' Cargo.toml || { echo "m1: gb-core missing from workspace"; exit 1; }
grep -q 'opengb' Cargo.toml || { echo "m1: opengb missing from workspace"; exit 1; }
if grep -rq 'unsafe' gb-core/src 2>/dev/null; then
    echo "m1: unsafe in gb-core (GOAL: no unsafe)"; exit 1
fi
grep -qE '^\[profile\.dev\]' Cargo.toml && grep -qE '^opt-level = 2' Cargo.toml || { echo "m1: [profile.dev] opt-level = 2 missing from Cargo.toml"; exit 1; }

cargo build --workspace
./verify.sh
echo "m1: ok"
