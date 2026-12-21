# DIRECTION

**Focus:** M3b MBC3 banking without clock — create `gb-core/tests/mbc3.rs` and implement the banking (check: `cargo test -q -p gb-core --test mbc3`), then M3 (`./checks/acceptance-m3.sh`). M2 and M3a are green; `./verify.sh` passes.

**Parked:** M4–M10 until M3 passes; the MBC3 clock, sound and GBC/SGB (non-goals in GOAL.md). Do not re-open the earlier-goal terminal checks (t1/t5/t6) on recorded failures alone — re-run one fresh first.

**Watch:** Recorded check failures go stale after a rename/fix (fresh `cargo test -q -p opengb --test info` and `--test info_mbc5` are both 6/6 green, despite the recorded `gb-cli`-package failures). Trust a fresh run over a recorded result before filing any fix.

**Rulings:**
- Release/CI is proved locally only (workflow parses, declares `v*` trigger + `opengb` asset, fresh clone builds and prints the manifest version); no check may require a tag, push, merge or published release — per PLAN.md header ruling, GOAL.md "Done means" notwithstanding.
- The loop's recorded `gb-cli`-package failures (`cli-info`, `help`, `ppu-reference`, etc.) are superseded by the M1a guard rename to `opengb`; M1a stays `[x]` and no re-verify/fix items were filed for them on that stale evidence (lead re-verified `cli-info` 6/6 green).
- `checks/m1.sh`…`m9.sh` are the previous goal's numbering and are never reused or re-run inside `acceptance-m*.sh` (wiki: Acceptance Checks, ruled out).
- The T6 white-boot probe was re-recorded (20,60)→(20,50) because Libbet's fade now starts at f51 with correct mid-scanline timing; the old golden pinned the buggy timing, not a regression to fix.
- dmg-acid2 is a single static reference image (wiki: Dmg Acid2) — identical frames are correct and the old `fx-a != fx-b` "animate" fix is ruled out, not to be re-filed.
- M2 is green: `ram_64kb.gb` fixed by gating the MBC1 secondary register by physical ROM/RAM size (wiki: MBC1 Banking); `./checks/acceptance-m2.sh` passes all 12 passable MBC1 + 8 MBC5 ROMs. Never file a fix from a recorded failure without a fresh run.
- M7b/M8b checks must convert the reference before comparing — `png.py grey` for Tobu's `screenshot1.bmp` and `png.py down2` for Renegade's 320×288 title (wiki: Acceptance Checks; `checks/acceptance-m7.sh`/`acceptance-m8.sh`) — the old direct `png.py cmp` legs could never pass on a correct build.
- M3b's red check is a missing test target (`no test target named mbc3 in gb-core`, rc 101), not a regression: the banking and its tests are simply not built yet, so M3b stays the single top unchecked item and no duplicate fix was filed. Fresh `python3 checks/t5_sizes.py` passes (`t5-sizes: ok`), so its recorded 173x56 failure is stale and no fix was filed for it either.
