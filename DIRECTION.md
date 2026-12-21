# DIRECTION

**Focus:** M1b → M1 terminal MVP under the `opengb` name (headless skeleton M1a is done), proved by `./checks/acceptance-m1.sh` — then M2 MBC1/MBC5. Do not start MBC3/timing/games before the terminal MVP is re-proved.

**Parked:** [devops] CI/release pipeline (moved behind the M1 `[ux]`); M3–M8 until M1/M2 land; the MBC3 clock, sound and GBC/SGB (non-goals in GOAL.md).

**Watch:** Recorded check failures went stale after the M1a guard fixes (last QA: `./verify.sh` green; lead re-ran `cargo test -q -p opengb --test info` → 6 passed). Trust a fresh run over a recorded `gb-cli`-era failure, and re-run one cheap failing check before filing any fix for it.

**Rulings:**
- Release/CI is proved locally only (workflow parses, declares `v*` trigger + `opengb` asset, fresh clone builds and prints the manifest version); no check may require a tag, push, merge or published release — per PLAN.md header ruling, GOAL.md "Done means" notwithstanding.
- The loop's recorded `gb-cli`-package failures (`cli-info`, `help`, `ppu-reference`, etc.) are superseded by the M1a guard rename to `opengb`; M1a stays `[x]` and no re-verify/fix items were filed for them on that stale evidence (lead re-verified `cli-info` 6/6 green).
- `checks/m1.sh`…`m9.sh` are the previous goal's numbering and are never reused or re-run inside `acceptance-m*.sh` (wiki: Acceptance Checks, ruled out).
- The T6 white-boot probe was re-recorded (20,60)→(20,50) because Libbet's fade now starts at f51 with correct mid-scanline timing; the old golden pinned the buggy timing, not a regression to fix.
