# DIRECTION.md

**Focus:** Clear the queued CI regression — the draft PR's CI is red (run
51582913506 per `openloop ci`): reproduce the failing step locally per the
item (the loop's `.git/openloop-ci-failed.log` is 0 bytes; the M1 commit's
new `./checks/g3-m1.sh` "Outcome 1 (goal 3 M1)" step is the prime suspect —
verify from the run's failed-step log, never assume), fix the cause in
code/tests/script without weakening the step, and prove it with
`/home/openloop/.local/bin/openloop ci` reporting green. Then M2:
`./checks/g3-m2.sh` (F5/F9 live).

**Parked:** M4+ colour work (cgb-acid2, interrupt_time, boot_regs-cgb),
M5–M7 Geometrix/µCity and M8 game list until M2–M3 land — GOAL.md: "Save
states come first, complete, before any colour work". No new
fix/re-verify/[ux] items: five unchecked [ux] items already exist.

**Watch:** CI went red right after the M1 commit added the `g3-m1.sh` step
to ci.yml, and the loop's failure log is empty (0 bytes) — take the failing
step from the run's log, not the file. wiki/State of M7's common thread
(fixed frame/screen premise) does not apply to goal 3's M7 (split==whole
equality at equal frame counts); its real risk is the colour state payload
(wiki Save States lists no BCPS/BCPD/OBPS/OBPD, VRAM/OAM banks, SVBK,
double speed) — M4 adds them, M7 proves them; the M4→M7 order holds.
Slowest recorded check 4m < 10m limit: no speed item.

**Rulings:**

- **Local-proof ruling (carried from PLAN.md header).** No check may require a tag, a push, a merge or a published release (a person does those after this goal). GOAL.md's "Done means" `v*` tag and ACCEPTANCE M9's tag wording are delivered locally: M9 bumps the version and leaves `release.yml` ready; a person pushes the tag. The CHECKS.md entry `version-bump` pins `opengb 0.2.0`; M9 updates the `version_bump` test's expected version to the new manifest version in the same increment, so that old pin stays green instead of being retired.
- **Check-script naming (carried).** Goal 3's one script per ACCEPTANCE milestone is `checks/g3-m1.sh` … `checks/g3-m9.sh`; `checks/acceptance-m*.sh` and `checks/m*.sh` belong to earlier goals and are not reused or re-run by this plan.
- **Harness merged into the milestones (this run).** The separate nine-script "Check harness" item is deleted: nine acceptance scripts in one item is a subsystem-sized milestone, and its red-first premise is false for `g3-m1.sh` (M1a already landed the split==whole mechanism, CHECKS `save-state`). Each milestone item lands its own `checks/g3-mN.sh` as its check, red-first while its feature is absent.
- **Item checks test only what the item adds (this run).** M1's script proves the libbet + RenegadeRush equalities and the `--log` equality for all three (tobu's PNG/`--dump-state`/`.sav` equality stays pinned by the `save-state` CHECKS bullet, not re-run); M4's script proves the colour legs only — earlier goals' ROM regressions stay in their own CHECKS bullets and the DONE gate, not re-run inside `g3-m4.sh`.
- **Release-prep check strengthened (this run).** Its old single grep (`## <manifest version>` in CHANGELOG.md) passes trivially today (## 0.2.0 exists) and after M9; it now also requires README to document `--save-state`, `--load-state`, F5, F9, `.sav`, colour and the game list (GOAL "Done means": README explains save states, what they do to the `.sav`, colour games, the game list).
- **[ux] items keep no check (carried).** The play is the check for the four [ux] items; if the loop later gates one, a local proof item replaces it then (as `m10-local` did for goal 2's M10).
- **No speed item (this run).** The slowest DONE-gate check is 4m (M7 logs), inside the 10m limit and proving a lot; no faster-check item added.
- **No wiring or fix items this run (this run).** The program runs end to end on its real inputs (goal 2 complete, M1a green, 114 checks pass); there is no failing or never-run check whose output the plan needs.
- **CI regression first, empty failure log (this run).** `openloop ci` reports the draft PR's CI red (run 51582913506); `.git/openloop-ci-failed.log` is 0 bytes, so the item's "read it first" leg yields nothing — the session takes the failing step from the run's failed-step log and reproduces per the item; the item stays above M2 because M9 ships through CI and a red PR blocks the goal.
- **Goal 3's M7 is not built on a ruled-out cause (this run).** wiki/State of M7's common thread (judging Tobu at a fixed frame/screen the ROM had not reached) targets goal 2's phase-matching M7; goal 3's M7 compares split vs whole runs of the same ROM at the same frame count, so phase cannot break it. Its real risk is the state payload missing colour fields (wiki Save States: no BCPS/BCPD/OBPS/OBPD, VRAM/OAM banks, SVBK, double speed) — M4 must add them and M7 proves them; the M4→M7 order holds, no rewrite.