#!/bin/sh
# acceptance-m6.sh — ACCEPTANCE M6: pause and steady speed. A scripted
# terminal play of libbet.gb presses `p`: the status line then says PAUSED
# while the picture (first 72 half-block rows) is unchanged, the status
# line lists the pause key, and `p` again resumes. Steady speed is pinned
# by the pacing tests in the CLI crate's tests/pacing.rs (schedule_next:
# behind schedule it resyncs and drops drawn frames, never game time;
# hold_expired keeps a tap sampled for several frames). The crate is
# renamed opengb -> opengb in M1a; the test file moves with it and this
# line then reads `-p opengb`. Exits 0 exactly when M6 is met.
set -eu
cd "$(dirname "$0")/.."

cargo build --release -p opengb
BIN=target/release/opengb
cargo test -q -p opengb --test pacing

printf 'wait LIBBET\nsleep 2\nscreen /tmp/opencode/m6.before.txt\nkey p\nsleep 1\nscreen /tmp/opencode/m6.paused.txt\nkey p\nsleep 1\nscreen /tmp/opencode/m6.resumed.txt\nkey q\nended\n' \
    | openloop play --size 160x80 -- "$BIN" roms/libbet.gb >/dev/null

grep -q PAUSED /tmp/opencode/m6.paused.txt || { echo "m6: paused screen does not say PAUSED"; exit 1; }
grep -qi pause /tmp/opencode/m6.before.txt || { echo "m6: status line does not list the pause key"; exit 1; }
head -72 /tmp/opencode/m6.before.txt > /tmp/opencode/m6.before.pic
head -72 /tmp/opencode/m6.paused.txt > /tmp/opencode/m6.paused.pic
cmp -s /tmp/opencode/m6.before.pic /tmp/opencode/m6.paused.pic \
    || { echo "m6: picture changed while paused"; exit 1; }
grep -q PAUSED /tmp/opencode/m6.resumed.txt && { echo "m6: still PAUSED after second p"; exit 1; }

echo "m6: ok"
