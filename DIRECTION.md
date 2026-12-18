# DIRECTION.md — gb-cli

**Focus:** M8a gate: run the item's rewritten check (`printf 'wait LIBBET\nkey Escape\nended\n' | openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb && cargo test -q -p gb-core --test libbet_title`) to close the rung; then M8 (`./checks/m8.sh`, after the script's two wait literals read LIBBET), then [ux], M9.

**Parked:** M9/[devops]/M10 behind M8; sound (non-goal); no new tooling; no new fix items while the [ux] item is open.

**Watch:** m8.sh died at step 1 on lowercase `wait Libbet` — the on-screen title is tile graphics and only the status line carries ASCII (uppercase LIBBET); every future `wait` literal must use that case. The never-run registry is stale a 5th time.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run (lead): the never-run registry is stale a 4th time — every listed item ([checks]/M1/M2/M3a/M3b/M3/M4/M5a/M5b/M5/M6/M7a/M7/[devops]) is `[x]` with recorded green (QA-PASS M7a 00:57, QA-PASS M7 01:28; verify.sh green after the last code change f8c736d) — trust NOTES + `.git/openloop-evidence`; nothing re-run.
- This run (lead): no tool item — the 5 `df` calls are a trivial disk-space probe before large `--log` runs, not a repeated expensive manual job; `openloop play`/`look`/`firstdiff` and `tools/trace` stay the tools.
- This run (lead, disputed M8a): premise "title screen" is false — v0.08 boots to the copyright screen (~frames 100–420) then the title/instructions screen (frame 600, verified in my own headless screenshots); the item is rewritten to "start screens" with the check literal `wait LIBBET` (case-sensitive wait; the item pre-authorized literal adjustment) plus libbet_title, and stays `- [ ]` until the gate re-runs it.
- This run (lead, m8.sh): observed red at step 1 `wait Libbet` ("not on screen after 10s", rc1) — same case-sensitivity family; the fix (waits read LIBBET) folds into M8's rung work, no separate fix: item because the unchecked [ux] item blocks new ones.
- This run (lead): never-run registry stale a 5th time; only new evidence this run is the M8a corrected check ("play: 3 steps passed", rc0) and m8.sh (rc1 above).