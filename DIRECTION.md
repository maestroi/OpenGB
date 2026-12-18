# DIRECTION.md — gb-cli

**Focus:** M5 — the all-in-one `cpu_instrs.gb` reports every test ok and ends `Passed all tests` over serial; proof: `./checks/m5.sh`. Ran it once today: red — tests 01–09 print `ok`, output stops at `10` under the default 2048 headless frames. First settle whether the all-in-one needs a larger `--frames` in m5.sh (individual 11 alone needed up to 2048), then suspect the CPU. Then M6, M7a/M7.

**Parked:** M8a/M8 Libbet (white screen per the [ux] pass) and M9/[devops]/M10 behind CPU correctness; sound (non-goal); no new tooling.

**Watch:** No check failed twice; keep rungs small (M5→M6→M7a→M7). Sessions: keep driving with `openloop play`/`openloop look` and diffing traces via `tools/trace` + `openloop firstdiff` — no hand-rolled tmux/sleep loops.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run (lead): the loop's "never run" list (plan [checks]/M1/M2/M3a/M3b/M3/M4/M5a/M5b/[devops]) is stale again — every listed item is `[x]` with recorded green (QA-PASS through M5b, 00:09) on the current tree; verify.sh recorded green after the last code change, so only `./checks/m5.sh` (never-run, top unchecked rung) was run once.
- This run (lead): the m5.sh red is the M5 rung's first observation, not a contradiction of any `[x]` (01–09 print ok; the run stops at `10` under the default 2048 frames) — no re-verify/fix item added; the unchecked M5 item is the equivalent line, and its session must settle the frame budget in m5.sh before suspecting the CPU.
- This run (lead): no tool item — the 18 `openloop play` + 13 `openloop look` calls are the loop's own tools doing their job; sessions keep using them plus `tools/trace` for reference-log diffs.
