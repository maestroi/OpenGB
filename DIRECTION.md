# DIRECTION.md

**Focus:** Land the goal-3 MVP, M1: `./checks/g3-m1.sh` — libbet and
RenegadeRush (plus the `--log` equality leg for tobu) each end a 300-frame
`--save-state` run continued in a new process by `--load-state --frames 300`
with the same screenshot, same `--dump-state` and same `--log` lines for
frames 300–600 as one 600-frame run. M1a already proved the mechanism on
tobu (CHECKS `save-state`: split==whole PNG+dump+sav); the item lands the
script red-first. The `[devops]` CI item above it is independent and may run
first; everything else waits on M1.

**Parked:** No colour work (M4+), Geometrix/µCity or the game list until
M1–M3 are done — GOAL.md: "Save states come first, complete, before any
colour work". No fix/re-verify/[ux] additions this run: the loop records 114
checks passing, M1a's check green in openloop.log, and four unchecked [ux]
items already exist.

**Watch:** wiki State of M7's common thread — failed attempts judged Tobu at
a frame/screen it had not reached. Goal 3's M7 is an equivalence check (same
frame counts both legs), so phase cannot break it; its real risk is the
payload: gb-core's state.rs predates colour (wiki Save States lists no
BCPS/BCPD/OBPS/OBPD, VRAM/OAM bank, SVBK, double speed) — M4 must extend the
state payload and M7 proves it. DONE gate's slowest check is 4m, inside the
10m limit: no speed item.

**Rulings:**

- **Local-proof ruling (carried from PLAN.md header).** No check may require a tag, a push, a merge or a published release (a person does those after this goal). GOAL.md's "Done means" `v*` tag and ACCEPTANCE M9's tag wording are delivered locally: M9 bumps the version and leaves `release.yml` ready; a person pushes the tag. The CHECKS.md entry `version-bump` pins `opengb 0.2.0`; M9 updates the `version_bump` test's expected version to the new manifest version in the same increment, so that old pin stays green instead of being retired.
- **Check-script naming (carried).** Goal 3's one script per ACCEPTANCE milestone is `checks/g3-m1.sh` … `checks/g3-m9.sh`; `checks/acceptance-m*.sh` and `checks/m*.sh` belong to earlier goals and are not reused or re-run by this plan.
- **Harness merged into the milestones (this run).** The separate nine-script "Check harness" item is deleted: nine acceptance scripts in one item is a subsystem-sized milestone, and its red-first premise is false for `g3-m1.sh` (M1a already landed the split==whole mechanism, CHECKS `save-state`). Each milestone item lands its own `checks/g3-mN.sh` as its check, red-first while its feature is absent.
- **Item checks test only what the item adds (this run).** M1's script proves the libbet + RenegadeRush equalities and the `--log` equality for all three (tobu's PNG/`--dump-state`/`.sav` equality stays pinned by the `save-state` CHECKS bullet, not re-run); M4's script proves the colour legs only — earlier goals' ROM regressions stay in their own CHECKS bullets and the DONE gate, not re-run inside `g3-m4.sh`.
- **Release-prep check strengthened (this run).** Its old single grep (`## <manifest version>` in CHANGELOG.md) passes trivially today (## 0.2.0 exists) and after M9; it now also requires README to document `--save-state`, `--load-state`, F5, F9, `.sav`, colour and the game list (GOAL "Done means": README explains save states, what they do to the `.sav`, colour games, the game list).
- **[ux] items keep no check (carried).** The play is the check for the four [ux] items; if the loop later gates one, a local proof item replaces it then (as `m10-local` did for goal 2's M10).
- **No speed item (this run).** The slowest DONE-gate check is 4m (M7 logs), inside the 10m limit and proving a lot; no faster-check item added.
- **No wiring or fix items this run (this run).** The program runs end to end on its real inputs (goal 2 complete, M1a green, 114 checks pass); there is no failing or never-run check whose output the plan needs.