#!/bin/sh
# verify.sh — this repo's own gate: build, tests, lint, format check.
# Runs only what the code itself contains. Goal acceptance checks
# (test ROM runs, screenshot compares, terminal play) belong to the plan
# items, not here. Exits non-zero on any failure.
set -e

cd "$(dirname "$0")"

if [ ! -f Cargo.toml ]; then
    echo "verify.sh: no Cargo.toml yet — nothing to check."
    exit 0
fi

cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check

echo "verify.sh: all checks passed."
