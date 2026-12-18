# DIRECTION.md — gb-cli

**Focus:** M8a — Libbet boots to its title screen in the terminal; proof is the item's inline check (`printf 'wait Libbet\nkey Escape\nended\n' | openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb`, literal adjusted if the title reads differently). Known state: pure white screen on the current tree (QA-PASS M7 reconfirmed it parked); acid2 + all 11 Blargg ROMs + doctor logs are green, so the gap is something libbet does that none of those exercise — diagnose by running it headless (--serial/--log, ROM ONLY, colour flag → DMG per GOAL facts), then M8 (`./checks/m8.sh`), then [ux], M9.

**Parked:** M8/M9/[devops]/M10 behind M8a; sound (non-goal); no new tooling.

**Watch:** the libbet white screen is the one open root cause, observed consistently since the first ux pass — attack it at M8a, not with fixes; the never-run registry is stale a 4th time — trust NOTES QA-PASS + `.git/openloop-evidence` over it.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run (lead): the never-run registry is stale a 4th time — every listed item ([checks]/M1/M2/M3a/M3b/M3/M4/M5a/M5b/M5/M6/M7a/M7/[devops]) is `[x]` with recorded green (QA-PASS M7a 00:57, QA-PASS M7 01:28; verify.sh green after the last code change f8c736d) — trust NOTES + `.git/openloop-evidence`; nothing re-run.
- This run (lead): no new items — the libbet white screen is owned by the top unchecked M8a rung (equivalent line exists; the [ux] pass already deferred it there); PLAN.md unchanged.
- This run (lead): no tool item — the 5 `df` calls are a trivial disk-space probe before large `--log` runs, not a repeated expensive manual job; `openloop play`/`look`/`firstdiff` and `tools/trace` stay the tools.
