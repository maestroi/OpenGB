# DIRECTION

**Focus:** M2b (fresh run: first `emulator-only/mbc5/*.gb` PASSes), then M2 — sole remaining failure is `test-roms/mooneye/emulator-only/mbc1/ram_64kb.gb` (serial `66 66 66 66 66 66` instead of `3 5 8 13 21 34`); the other 19 MBC1/MBC5 ROMs PASS. Prove it with `./checks/acceptance-m2.sh`.

**Parked:** M3–M10 until M2 passes; the MBC3 clock, sound and GBC/SGB (non-goals in GOAL.md). Do not re-open the earlier-goal terminal checks (t1/t5/t6) on recorded failures alone — re-run one fresh first.

**Watch:** Recorded check failures go stale after a rename/fix (fresh `cargo test -q -p opengb --test info` and `--test info_mbc5` are both 6/6 green, despite the recorded `gb-cli`-package failures). Trust a fresh run over a recorded result before filing any fix.

**Rulings:**
- Release/CI is proved locally only (workflow parses, declares `v*` trigger + `opengb` asset, fresh clone builds and prints the manifest version); no check may require a tag, push, merge or published release — per PLAN.md header ruling, GOAL.md "Done means" notwithstanding.
- The loop's recorded `gb-cli`-package failures (`cli-info`, `help`, `ppu-reference`, etc.) are superseded by the M1a guard rename to `opengb`; M1a stays `[x]` and no re-verify/fix items were filed for them on that stale evidence (lead re-verified `cli-info` 6/6 green).
- `checks/m1.sh`…`m9.sh` are the previous goal's numbering and are never reused or re-run inside `acceptance-m*.sh` (wiki: Acceptance Checks, ruled out).
- The T6 white-boot probe was re-recorded (20,60)→(20,50) because Libbet's fade now starts at f51 with correct mid-scanline timing; the old golden pinned the buggy timing, not a regression to fix.
- Recorded `gb-cli`-era failures are stale evidence only: fresh re-runs on 2026-12-21 show `info` 6/6 and `info_mbc5` 6/6 green and `acceptance-m2.sh` failing only on `mbc1/ram_64kb.gb`; never file a fix from a recorded failure without a fresh run.
- dmg-acid2 is a single static reference image (wiki: Dmg Acid2) — identical frames are correct and the old `fx-a != fx-b` "animate" fix is ruled out, not to be re-filed.
