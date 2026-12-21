#!/bin/sh
# m9.sh — ACCEPTANCE M9: CI workflows exist, parse and declare their triggers,
# and ci.yml runs the GOAL "Done means" outcomes 1-3 and 5 headless; README
# covers install/keys/--info/headless/types; a fresh clone builds and its binary
# prints the manifest version. Exits 0 exactly when M9 is met.
set -e
cd "$(dirname "$0")/.."

# Workflows exist, parse, and release declares its v* tag trigger.
python3 -c "import yaml,glob; fs=sorted(glob.glob('.github/workflows/*.yml')); assert fs, 'no workflows'; [yaml.safe_load(open(f)) for f in fs]; print('parsed:', fs)"
grep -qE 'v\*|tags' .github/workflows/release.yml || { echo "m9: release.yml has no v* tag trigger"; exit 1; }
grep -q 'clippy' .github/workflows/ci.yml || { echo "m9: ci.yml does not run clippy"; exit 1; }
grep -q 'fmt' .github/workflows/ci.yml || { echo "m9: ci.yml does not run fmt"; exit 1; }
grep -q 'fetch-test-roms' .github/workflows/ci.yml || { echo "m9: ci.yml does not download test ROMs"; exit 1; }
# GOAL "Done means": outcomes 1-3 and 5 headless in CI (ROMs from REFERENCES.md).
grep -q 'cpu_instrs' .github/workflows/ci.yml || { echo "m9: ci.yml does not run outcome 1 (cpu_instrs)"; exit 1; }
grep -q 'instr_timing' .github/workflows/ci.yml || { echo "m9: ci.yml does not run outcome 2 (instr_timing)"; exit 1; }
grep -q 'reference-dmg' .github/workflows/ci.yml || { echo "m9: ci.yml does not run outcome 3 (reference-dmg compare)"; exit 1; }
grep -q -- '--info' .github/workflows/ci.yml || { echo "m9: ci.yml does not run outcome 5 (--info)"; exit 1; }

# README covers install, keys, --info, headless options and cartridge types.
for w in install key --info --headless 'ROM ONLY' MBC1; do
    grep -qi -- "$w" README.md || { echo "m9: README does not cover '$w'"; exit 1; }
done

# Fresh clone builds (the local release proof); everything below runs the
# binary that clone built, not a local target/.
rm -rf /tmp/opencode/fresh
git clone -q . /tmp/opencode/fresh
cargo build --manifest-path /tmp/opencode/fresh/Cargo.toml
FRESH=/tmp/opencode/fresh/target/debug/opengb
test -x "$FRESH" || { echo "m9: fresh clone produced no opengb binary"; exit 1; }

# Version single-sourced in the root Cargo.toml and printed by the fresh binary.
v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1)
test -n "$v" || { echo "m9: no version in Cargo.toml"; exit 1; }
"$FRESH" --version | grep -q "$v" || { echo "m9: fresh opengb --version does not print $v"; exit 1; }

# Outcome 5 headless as a smoke test (outcomes 1-3 run headless in CI via m5/m6/m3).
"$FRESH" --info roms/libbet.gb | grep -q 'LIBBET' || { echo "m9: --info libbet failed"; exit 1; }

echo "m9: ok"
