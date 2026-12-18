# DIRECTION.md — gb-cli

**Focus:** M10 Release play — the last rung: a from-source install plays Libbet end to end; the M10 item's inline check proves it (fresh clone → `cargo build --release` → `openloop play --pace 0` wait LIBBET → Enter → Up roll → `! cmp` → lookshape 64). [devops] needs no session: its check ran once and passes (changelog-ok rc0); the gate closes it.

**Parked:** sound (non-goal); no new tooling — the 15 `openloop play` / 8 `openloop look` calls are the loop's own tools doing the job, sessions keep using them (see Rulings); no new fix:/re-verify:/[ux] items while M10 stands.

**Watch:** the never-run registry is stale a 7th time — all 16 listed items are `[x]` with recorded green (M9 QA-PASS 09:52, verify.sh rc0 after the last code change); do not re-run recorded passes, the DONE gate does.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run (lead, disputed M8a): premise "title screen" is false — v0.08 boots to the copyright screen (~frames 100–420) then the title/instructions screen (frame 600, verified in my own headless screenshots); the item was rewritten to "start screens" with the check literal `wait LIBBET` (case-sensitive wait; the item pre-authorized literal adjustment) plus libbet_title (M8a since closed green by the gate).
- This run (lead): no tool item — the repeated `sleep`/`openloop play`/`openloop look` jobs are exactly what the loop's own `openloop play`/`look` (text-waiting) and `tools/trace` already do; sessions use them instead of guessed sleeps; re-confirmed this run (the 15 play / 8 look calls are the tools' own jobs, not a repeated manual job a tools/ helper should replace).
- This run (lead): the never-run registry is stale a 7th time — all 16 listed items ([checks]/M1/M3a/[devops]CI/M2/M3b/M3/M4/M5a/M5b/M5/M6/M7a/M7/M8a/M8/M9/[ux]) are `[x]` with recorded green (M9 QA-PASS 09:52; verify.sh rc0 after the last code change) — nothing re-run; the one never-run check whose output I needed ([devops] inline CHANGELOG grep) ran once and passes (changelog-ok rc0).
- This run (lead): TRY-IT.md never existed and GOAL.md never names it (GOAL's doc ask is the README, already proved by M9's check) — the [devops] item is rewritten to the CHANGELOG-section claim its check proves; no item asks for a file the goal does not require.
- This run (lead): M10's "(no check: the play is the check)" contradicted PLAN's own rule that every item names one shell command — rewritten to an inline check (fresh clone → release build → `openloop play` libbet with m8.sh's proven sequence → `! cmp` roll gate → lookshape 64); every element confirmed in checks/m8.sh/m9.sh and their recorded greens, so the check can pass.
