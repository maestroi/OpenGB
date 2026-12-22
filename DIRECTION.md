# DIRECTION

**Focus:** M4 `mem_timing` — fresh `./checks/acceptance-m4.sh` fails: `01:01  02:01  03:01 / Failed 3 tests.` First do the fix above it (trim `checks/acceptance-m4.sh` to the mem_timing leg only), then M4 (check: `./checks/acceptance-m4.sh`). All three subtests (01 read, 02 write, 03 modify timing) fail, so this is cycle-accurate memory-access timing (GOAL: reads next-to-last cycle, writes last cycle), not the timer/DMA suites that are already green.

**Parked:** M5–M10 until M4 passes; the MBC3 clock, sound and GBC/SGB (non-goals in GOAL.md). Do not re-open the earlier-goal terminal checks (t1/t5/t6) on recorded failures alone — re-run one fresh first; recorded `gb-cli`-package failures are stale after the `opengb` rename.

**Watch:** Timer and DMA/interrupt Mooneye suites went green while `mem_timing` stayed 3/3 red — greens in neighbouring suites do not prove cycle-accurate access timing. Also: a check piped through `head -n 60` reports a spurious SIGPIPE exit (the verify.sh run this review) — cap output with `tail`, never `head`, when the exit code matters.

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
