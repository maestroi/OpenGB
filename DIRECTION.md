# DIRECTION.md — gb-cli

**Focus:** M7a — wire `--log FILE` (one Gameboy Doctor line per executed instruction, before it runs; LY reads $90 in log mode only). Ran its check once today: red — `gb-cli: unknown flag --log`, the flag is not wired. Proof: the M7a inline check in PLAN.md (`cargo run -q -p gb-cli -- --headless --log /tmp/opencode/m7a.log roms/dmg-acid2.gb && head -1 /tmp/opencode/m7a.log | grep -qE` the full regex). Then M7 (`./checks/m7.sh`), then M8a.

**Parked:** M8a/M8 Libbet (white screen per the [ux] pass) behind M7; M9/[devops]/M10 behind that; sound (non-goal); no new tooling.

**Watch:** no check failed twice; the loop's never-run registry is stale a third time (M5/M6 green recorded 00:24/00:41) — trust NOTES QA-PASS + `.git/openloop-evidence` over it. Keep rungs small (M7a→M7→M8a→M8); diff traces with `tools/trace` + `openloop firstdiff`, never hand-rolled loops.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run (lead): the loop's "never run" list (plan [checks]/M1/M2/M3a/M3b/M3/M4/M5a/M5b/[devops]) is stale again — every listed item is `[x]` with recorded green (QA-PASS through M5b, 00:09) on the current tree; verify.sh recorded green after the last code change, so only `./checks/m5.sh` (never-run, top unchecked rung) was run once.
- This run (lead): no tool item — the 18 `openloop play` + 13 `openloop look` calls are the loop's own tools doing their job; sessions keep using them plus `tools/trace` for reference-log diffs.
- This run (lead): the never-run list is stale a third time — M5/M6 closed green at 00:24/00:41 with recorded evidence (QA-PASS, `.git/openloop-evidence/m5.txt` + `m6.txt`, verify.sh green after the last code change); the frame-budget guess was confirmed by the M5 session (default 2048→4096, not a CPU bug) — no re-verify items for M5/M6.
- This run (lead): M7a's inline check run once — red, `gb-cli: unknown flag --log`; the unchecked M7a line is the equivalent line, so no new fix item; the M7a session wires `--log` in gb-cli until that check passes, before M7.
- This run (lead): no fix:/re-verify:/[ux] items added — an unchecked [ux] item already exists (none may be added while one exists), and every failing check has an equivalent unchecked line; PLAN.md unchanged.
