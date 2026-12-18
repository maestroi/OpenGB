# DIRECTION.md — gb-cli

**Focus:** the `[ux]` Second real use rung: a session blind to the author's notes plays Libbet in the real terminal (title → Closet floor, roll, jump, reset combo) and reports a verdict — the play is the check, evidence under `.git/openloop-evidence/ux/`; then M9 (`./checks/m9.sh`). Drive the UI with `openloop play`/`look` text-waits, not hand-typed `sleep` (28 sleeps since last review).

**Parked:** M10 behind M9/[devops]; sound (non-goal); no new tooling (openloop play/look/sst and tools/trace already do the repeated jobs); no new fix:/re-verify:/[ux] items while the open [ux] item stands.

**Watch:** the never-run registry is stale a 6th time — every listed item is `[x]` with recorded green (M8 + QA-PASS 09:21, verify.sh rc0 after the last code change); do not re-run recorded passes. The hand-run `sleep`/`openloop play`/`look` counts are sessions doing by hand what the loop's tools already do. m8.sh wait literals must read `LIBBET` (uppercase; the screen title is tile graphics).

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run (lead): the never-run registry is stale a 4th time — every listed item ([checks]/M1/M2/M3a/M3b/M3/M4/M5a/M5b/M5/M6/M7a/M7/[devops]) is `[x]` with recorded green (QA-PASS M7a 00:57, QA-PASS M7 01:28; verify.sh green after the last code change f8c736d) — trust NOTES + `.git/openloop-evidence`; nothing re-run.
- This run (lead): no tool item — the 5 `df` calls are a trivial disk-space probe before large `--log` runs, not a repeated expensive manual job; `openloop play`/`look`/`firstdiff` and `tools/trace` stay the tools.
- This run (lead, disputed M8a): premise "title screen" is false — v0.08 boots to the copyright screen (~frames 100–420) then the title/instructions screen (frame 600, verified in my own headless screenshots); the item is rewritten to "start screens" with the check literal `wait LIBBET` (case-sensitive wait; the item pre-authorized literal adjustment) plus libbet_title, and stays `- [ ]` until the gate re-runs it.
- This run (lead): never-run registry stale a 5th time; only new evidence this run is the M8a corrected check ("play: 3 steps passed", rc0) and m8.sh (rc1 above).
- This run (lead): never-run registry stale a 6th time — every listed item ([checks]/M1/M2/M3a/M3b/M3/M4/M5a/M5b/M5/M6/M7a/M7/[devops]/M8a plus one) is `[x]` (archived in PLAN-archive.md or checked in PLAN.md) with recorded green (MILESTONE-MET ends at M8; QA-PASS M8 09:21 ran verify.sh rc0 after the last code change 6b9a5cd) — nothing re-run.
- This run (lead): no tool item — the repeated `sleep`/`openloop play`/`openloop look` jobs are exactly what the loop's own `openloop play`/`look` (text-waiting) and `tools/trace` already do; sessions use them instead of guessed sleeps (recorded in Focus). CHECKS.md gains a weakness note on libbet-title's uniformity-only assertion (weak alone; m8.sh is the render gate — no strengthening item since M8a is not covered only by it).
