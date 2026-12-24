#!/bin/sh
# acceptance-m10.sh — ACCEPTANCE M10: docs, CI and release readiness,
# proved locally only (no tag, push or published release is required).
# Workflows parse, the release workflow declares its v* tag trigger and
# opengb asset, CI runs the Mooneye and Blargg mem_timing outcomes
# headless, the manifest version is a minor bump from 0.1.0 and a fresh
# clone builds a binary printing it, README/CHANGELOG cover this goal.
# Exits 0 exactly when M10 is met.
set -eu
cd "$(dirname "$0")/.."

python3 -c "import yaml, glob; fs=sorted(glob.glob('.github/workflows/*.yml')); assert fs, 'no workflows'; [yaml.safe_load(open(f)) for f in fs]; print('parsed:', fs)"
grep -qE 'v\*|tags' .github/workflows/release.yml || { echo "m10: release.yml has no v* tag trigger"; exit 1; }
grep -q 'opengb' .github/workflows/release.yml || { echo "m10: release.yml has no opengb asset"; exit 1; }
grep -q 'opengb' .github/workflows/ci.yml || { echo "m10: ci.yml has no opengb"; exit 1; }
grep -q 'fetch-mooneye' .github/workflows/ci.yml || { echo "m10: ci.yml does not fetch Mooneye"; exit 1; }
grep -q 'run-mooneye' .github/workflows/ci.yml || { echo "m10: ci.yml does not run Mooneye headless"; exit 1; }
grep -q 'mem_timing' .github/workflows/ci.yml || { echo "m10: ci.yml does not run mem_timing headless"; exit 1; }
grep -q 'fetch-test-roms' .github/workflows/ci.yml || { echo "m10: ci.yml does not fetch Blargg ROMs"; exit 1; }

v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1)
test -n "$v" || { echo "m10: no version in Cargo.toml"; exit 1; }
python3 - "$v" <<'EOF' || { echo "m10: version $v is not a minor bump from 0.1.0"; exit 1; }
import sys
parts = sys.argv[1].split('.')
assert len(parts) == 3 and parts[0] == '0' and int(parts[1]) >= 2 and int(parts[2]) >= 0, sys.argv[1]
EOF
grep -q "^## $v\$" CHANGELOG.md || { echo "m10: CHANGELOG.md has no section for $v"; exit 1; }
for w in MBC3 MBC5 'battery' pause timing; do
    awk -v h="## $v" '$0 == h { insec = 1; next } insec && /^## / { exit } insec' CHANGELOG.md \
        | grep -qi "$w" || { echo "m10: CHANGELOG section for $v does not mention $w"; exit 1; }
done

grep -qi '^# OpenGB' README.md || { echo "m10: README is not titled OpenGB"; exit 1; }
for w in MBC3 MBC5 '.sav' pause 'not emulated'; do
    grep -qi -- "$w" README.md || { echo "m10: README does not cover '$w'"; exit 1; }
done
grep -q 'gb-cli' README.md && { echo "m10: README still uses gb-cli"; exit 1; }

# Fresh clone builds and its binary prints the manifest version.
rm -rf /tmp/opencode/fresh
git clone -q . /tmp/opencode/fresh
cargo build --manifest-path /tmp/opencode/fresh/Cargo.toml -p opengb >/dev/null
FRESH=/tmp/opencode/fresh/target/debug/opengb
test -x "$FRESH" || { echo "m10: fresh clone produced no opengb binary"; exit 1; }
"$FRESH" --version | grep -q "^opengb $v" || { echo "m10: fresh opengb --version does not print 'opengb $v'"; exit 1; }

echo "m10: ok"
