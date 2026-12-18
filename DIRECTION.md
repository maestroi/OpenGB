# DIRECTION.md — gb-cli

**Focus:** goal met — DONE re-claimed at af575a7; the DONE gate re-runs every check (release-tag part passes per Rulings, tag set by a person; suggested v0.1.0). Hold the tree; any future session works only on a newly failing check.

**Parked:** sound (non-goal); no new tooling — the `openloop play`/`look` text-wait jobs are the loop's own tool doing its job, and the `python3 -` calls are covered by checks/png.py + lookshape.py; no fix:/re-verify:/[ux] items — the plan is exhausted with every item `[x]` green.

**Watch:** (1) The M10 roll gate is probabilistic by game design (RANDOMIZE_SEED seeds the floor by the vblank counter at Start; keys are delivered — attribution settled, NOTES [m10-regression]); if it ever reddens en masse, clear leaked box-loading processes first (loadavg shifts Start frames), then suspect the emulator. (2) The never-run registry is stale a 9th time — all plan items are `[x]` with recorded greens; do not re-run recorded passes.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run (lead): no tool item — the repeated `sleep`/`openloop play`/`openloop look` jobs are exactly what the loop's own `openloop play`/`look` (text-waiting) and `tools/trace` already do; sessions use them instead of guessed sleeps; re-confirmed this run (the 15 play / 8 look calls are the tools' own jobs, not a repeated manual job a tools/ helper should replace).
- This run (lead): M10's "(no check: the play is the check)" contradicted PLAN's own rule that every item names one shell command — rewritten to an inline check (fresh clone → release build → `openloop play` libbet with m8.sh's proven sequence → `! cmp` roll gate → lookshape 64); every element confirmed in checks/m8.sh/m9.sh and their recorded greens, so the check can pass.
- This run (lead): DONE re-claimed at af575a7 — no source changed since f233876 where the 16 CHECKS.md greens were recorded (`git diff --name-only f233876..HEAD` → only MILESTONE-MET/notes), so the loop's 35 recorded passes stand in for running them; no check re-run (recorded results stand in; never re-run a pass).
- This run (lead): the one done-gate failure (M10 roll, 10:35) is not re-run here — attributed to the game's RANDOMIZE_SEED floor randomness (keys delivered, NOTES [m10-regression]) and recorded green 7/7 + 3/3 on this tree since; the gate stays as-is (weakening it is forbidden; the product is correct).
