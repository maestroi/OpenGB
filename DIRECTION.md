# DIRECTION.md

**Focus:** Land M3 — bad states are refused politely: `./checks/g3-m3.sh`
(another game's state, a cut-off file, changed bytes and a foreign format
version each give one line saying what is wrong; in-game the game simply
goes on; with `--load-state` exit code 1; never a panic, never a
half-loaded game). The `[ux]` save-state play above it carries no check per
the [ux] ruling; if the loop gates it, replace it with a local-proof item
then. Then M4 colour (`./checks/g3-m4.sh`) — its state-payload legs
(BCPS/BCPD/OBPS/OBPD, VRAM/OAM banks, SVBK, double speed, wiki/Save States)
must land before M7 can pass.

**Parked:** M4+ colour work until M3 lands — GOAL.md: "Save states come
first, complete, before any colour work". No new fix/re-verify/[ux] items:
five unchecked [ux] items already exist. Do not chase GitHub CI red from
here: it is account billing, fixable only by a person (deleted-regression-
item ruling). No speed item: slowest recorded check 4m < 10m limit.

**Watch:** No failure pattern: M1a/M1/M2 all landed green with every loop
check passing (116 recorded, 0 failing; verify.sh re-run green this run).
The one recurring loop behaviour to keep screening: auto-added regression
items from external signals (the red PR CI turned out to be billing) —
check fixability before planning them (CI ruling). M4→M7 order holds: M7's
real risk is the colour state payload, not measurement phase (M7 ruling).

**Rulings:**

- **Local-proof ruling (carried from PLAN.md header).** No check may require a tag, a push, a merge or a published release (a person does those after this goal). GOAL.md's "Done means" `v*` tag and ACCEPTANCE M9's tag wording are delivered locally: M9 bumps the version and leaves `release.yml` ready; a person pushes the tag. The CHECKS.md entry `version-bump` pins `opengb 0.2.0`; M9 updates the `version_bump` test's expected version to the new manifest version in the same increment, so that old pin stays green instead of being retired.
- **Check-script naming (carried).** Goal 3's one script per ACCEPTANCE milestone is `checks/g3-m1.sh` … `checks/g3-m9.sh`; `checks/acceptance-m*.sh` and `checks/m*.sh` belong to earlier goals and are not reused or re-run by this plan.
- **Harness merged into the milestones (this run).** The separate nine-script "Check harness" item is deleted: nine acceptance scripts in one item is a subsystem-sized milestone, and its red-first premise is false for `g3-m1.sh` (M1a already landed the split==whole mechanism, CHECKS `save-state`). Each milestone item lands its own `checks/g3-mN.sh` as its check, red-first while its feature is absent.
- **Item checks test only what the item adds (this run).** M1's script proves the libbet + RenegadeRush equalities and the `--log` equality for all three (tobu's PNG/`--dump-state`/`.sav` equality stays pinned by the `save-state` CHECKS bullet, not re-run); M4's script proves the colour legs only — earlier goals' ROM regressions stay in their own CHECKS bullets and the DONE gate, not re-run inside `g3-m4.sh`.
- **Release-prep check strengthened (this run).** Its old single grep (`## <manifest version>` in CHANGELOG.md) passes trivially today (## 0.2.0 exists) and after M9; it now also requires README to document `--save-state`, `--load-state`, F5, F9, `.sav`, colour and the game list (GOAL "Done means": README explains save states, what they do to the `.sav`, colour games, the game list).
- **[ux] items keep no check (carried).** The play is the check for the four [ux] items; if the loop later gates one, a local proof item replaces it then (as `m10-local` did for goal 2's M10).
- **No speed item (this run).** The slowest DONE-gate check is 4m (M7 logs), inside the 10m limit and proving a lot; no faster-check item added. Still holds: the 34m acceptance round splits into 67 checks, none past 4m.
- **No wiring or fix items this run (this run).** The program runs end to end on its real inputs (goal 2 complete, M1a green, 114 checks pass); there is no failing or never-run check whose output the plan needs. Holds again this run: `./verify.sh` → "verify.sh: all checks passed." and the loop recorded 115 pass, no failing check.
- **Goal 3's M7 is not built on a ruled-out cause (this run).** wiki/State of M7's common thread (judging Tobu at a fixed frame/screen the ROM had not reached) targets goal 2's phase-matching M7; goal 3's M7 compares split vs whole runs of the same ROM at the same frame count, so phase cannot break it. Its real risk is the state payload missing colour fields (wiki Save States: no BCPS/BCPD/OBPS/OBPD, VRAM/OAM banks, SVBK, double speed) — M4 must add them and M7 proves them; the M4→M7 order holds, no rewrite.
- **CI regression item deleted, superseding the earlier "CI regression first" ruling (this run).** The disputed item's premise is false: the PR's red CI is account billing ("The job was not started because recent account payments have failed or your spending limit needs to be increased", runs 51580220901 / 51582913506 / 51583168488; wiki/CI Billing Failure.md) — only a person can fix it, the same category as the local-proof ruling's tag/push/merge; no code defect is evidenced (`g3-m1.sh` and `./verify.sh` both pass on a fresh clone of the merged tree, headless). Every local rewrite would only re-run checks that already exist ([devops]'s fresh-clone workflow proof, the `g3-m1` CHECKS bullet, M9's CI-legs proof), so the item is deleted as a duplicate of M9's local CI proof — GOAL.md's "CI also runs outcomes 1, 3, 4 and 7 headless" stays with M9 — and M2 is no longer held behind a human-only fix. The earlier ruling that the item "stays above M2 because M9 ships through CI and a red PR blocks the goal" no longer applies: a red billing run cannot block any build work, and the PR merges only after a person acts.
- **No PLAN.md change this run (this run).** The loop recorded 116 pass / 0 fail; the two never-run checks (`M1a Walking skeleton`, `[devops] CI + release pipeline`) are `- [x]` items with QA-passed evidence in NOTES.md and their outputs were not needed for planning; `./verify.sh` re-run green (1m41s, tree clean at 73f2dfd). No wiring gap (the program runs end to end), no failing check, and no fix/re-verify/[ux] item added — five unchecked [ux] items exist. Next real work is M3 (`./checks/g3-m3.sh`, red-first on the current build where corrupt states are still silent in-game per wiki/Save States).