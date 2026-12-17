# DIRECTION.md — gb-cli

**Focus:** M5a — `01-special` prints `Passed` over serial: `./checks/fetch-test-roms.sh && cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed`; then M5b (all 11), then M5 (cpu_instrs). The [ux] play above it is a judgment pass — no code change unless it finds a real defect.

**Parked:** M7 logs/M8 Libbet behind CPU correctness (M5/M6); CI outcome runs until the emulator works (M9); sound (non-goal); no new check tooling.

**Watch:** No red check; M5 is the first ground truth that can fail for real — keep rungs small (M5a→M5b→M5), don't start M6 until M5b green.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run: the CLI is a stub, so the wire-up increment sits at the top of the unchecked items and the old M3a line merged into it (they verified the same command).
- This run (lead): the loop had never run the [checks]/M1/M3a item checks; each was run once and passes rc0, so the stack is wired end to end (blank frame is M3b's job): no wiring increment, no PLAN edit, and evidence files already follow `<check>.png / <check>.ref.png / <check>.txt`.
- This run (lead): the loop's "never run" list (plan [checks]/M1/M3a/[devops]/M2/M3b/M3/M4) is stale — those items are `[x]` with recorded green + QA-PASS output in openloop.log/NOTES.md; verify.sh ran once and is green (rc0), no check re-run, no PLAN edit (every check passes).
- This run (lead): no new tool item — the 40 manual `python3 -` calls are QA's independent verification (header dumps, corrupted-reference controls); checks/png.py + openloop look/firstdiff already cover the repeated jobs (carried from the "no new check tooling" parked ruling).
