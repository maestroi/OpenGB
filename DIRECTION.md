# DIRECTION

**Focus:** M5 Battery saves survive restart — fresh `./checks/acceptance-m5.sh` fails: `m5: no .sav written for battery ROM`. Next session works on M5 only (check: `./checks/acceptance-m5.sh`).

**Parked:** M6–M10 until M5 passes; the MBC3 clock, sound and GBC/SGB (non-goals in GOAL.md). Do not re-open the earlier-goal terminal checks (t1/t5/t6) on recorded failures alone — re-run one fresh first; recorded `gb-cli`-package failures are stale after the `opengb` rename.

**Watch:** M4 needed a split reload model (IF at 4 ticks, TMA copy at 5) after a single delay satisfied neither suite — a fix that greens one neighbouring suite can still break another; keep the full timer/DMA/interrupt legs in the DONE-gate mindset while touching timing. Cap check output with `tail`, never `head`, when the exit code matters (SIGPIPE).

**Rulings:**
- Release/CI is proved locally only (workflow parses, declares `v*` trigger + `opengb` asset, fresh clone builds and prints the manifest version); no check may require a tag, push, merge or published release — per PLAN.md header ruling, GOAL.md "Done means" notwithstanding.
- The loop's recorded `gb-cli`-package failures (`cli-info`, `help`, `ppu-reference`, etc.) are superseded by the M1a guard rename to `opengb`; M1a stays `[x]` and no re-verify/fix items were filed for them on that stale evidence (lead re-verified `cli-info` 6/6 green).
- `checks/m1.sh`…`m9.sh` are the previous goal's numbering and are never reused or re-run inside `acceptance-m*.sh` (wiki: Acceptance Checks, ruled out).
- The T6 white-boot probe was re-recorded (20,60)→(20,50) because Libbet's fade now starts at f51 with correct mid-scanline timing; the old golden pinned the buggy timing, not a regression to fix.
- dmg-acid2 is a single static reference image (wiki: Dmg Acid2) — identical frames are correct and the old `fx-a != fx-b` "animate" fix is ruled out, not to be re-filed.
- M2 is green: `ram_64kb.gb` fixed by gating the MBC1 secondary register by physical ROM/RAM size (wiki: MBC1 Banking); `./checks/acceptance-m2.sh` passes all 12 passable MBC1 + 8 MBC5 ROMs. Never file a fix from a recorded failure without a fresh run.
- M7b/M8b checks must convert the reference before comparing — `png.py grey` for Tobu's `screenshot1.bmp` and `png.py down2` for Renegade's 320×288 title (wiki: Acceptance Checks; `checks/acceptance-m7.sh`/`acceptance-m8.sh`) — the old direct `png.py cmp` legs could never pass on a correct build.
- M3b's red check is a missing test target (`no test target named mbc3 in gb-core`, rc 101), not a regression: the banking and its tests are simply not built yet, so M3b stays the single top unchecked item and no duplicate fix was filed. Fresh `python3 checks/t5_sizes.py` passes (`t5-sizes: ok`), so its recorded 173x56 failure is stale and no fix was filed for it either.
- M4's check must test only what M4 adds: `checks/acceptance-m4.sh` re-ran the M4a/M4b Mooneye suites, duplicating two checked items the DONE gate re-runs anyway, so a fix item trims it to the `mem_timing` serial leg only (ruling: an item's check never re-runs other items' checks, per PLAN.md header).
- M4 is closed: `./checks/acceptance-m4.sh` passes (`01:ok 02:ok 03:ok / Passed all tests`); the previous DIRECTION's M4 focus is stale, M5 is next, and no M4 fix/re-verify item may be re-filed on the old `Failed 3 tests` evidence.
