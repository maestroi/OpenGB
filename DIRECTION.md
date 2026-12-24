# DIRECTION.md

**Focus:** Land M5 — Geometrix plays in colour: it boots (MBC5+RAM+BATTERY,
$0143=$80 → CGB), its title/play screens carry the colours of the two upper
pictures of its `screenshots.png`, arrows move the cursor / `X` swaps / `Enter`
pauses, and a headless run renders without error with PC advancing — proved by
`./checks/g3-m5.sh` (M5 lands that script + its CHECKS.md bullet). M4 is
discharged (`g3-m4a`/`g3-m4b` landed; `boot_regs-cgb` ruled away, below), so
nothing blocks M5.

**Parked:** M6+ (µCity) until M5 lands (GOAL order: Geometrix before µCity).
Terminal colour (GOAL Convention: kitty/iTerm/sixel/half-block) stays gated by
the no-check [ux] Colour-play item — do not start a separate terminal-colour
build before M5, and add no fix/[ux] item while four [ux] items are unchecked;
gate it with a local proof item only when a slot frees. Do not chase GitHub CI
red (account billing, person-only). No speed item: slowest recorded check 4m <
10m limit.

**Watch:** M4c's `boot_regs-cgb` leg was the whole remaining M4 work and is
unmeetable by GOAL's own pins — ruled away this run, so M4 needs no further
increment; do not re-plan a console-model flag or a `g3-m4.sh` that only re-runs
`g3-m4a`/`g3-m4b`. Terminal colour is still grey in the render paths (wiki/CGB
Colour) and gated only by a person's play — the first thing to give a local check
once an item slot frees. M7's risk stays the colour state-payload (palette-index
/BCPS–OBPD, SVBK), not measurement phase (M7 ruling; wiki/State of M7). Keep
using `tools/stateinfo` for state decoding.

**Rulings:**

- **Local-proof ruling (carried from PLAN.md header).** No check may require a tag, a push, a merge or a published release (a person does those after this goal). GOAL.md's "Done means" `v*` tag and ACCEPTANCE M9's tag wording are delivered locally: M9 bumps the version and leaves `release.yml` ready; a person pushes the tag. The CHECKS.md entry `version-bump` pins `opengb 0.2.0`; M9 updates the `version_bump` test's expected version to the new manifest version in the same increment, so that old pin stays green instead of being retired.
- **Check-script naming (carried).** Goal 3's one script per ACCEPTANCE milestone is `checks/g3-m1.sh` … `checks/g3-m9.sh`; `checks/acceptance-m*.sh` and `checks/m*.sh` belong to earlier goals and are not reused or re-run by this plan.
- **Harness merged into the milestones (carried).** The separate nine-script "Check harness" item is deleted: nine acceptance scripts in one item is a subsystem-sized milestone, and its red-first premise is false for `g3-m1.sh` (M1a already landed the split==whole mechanism, CHECKS `save-state`). Each milestone item lands its own `checks/g3-mN.sh` as its check, red-first while its feature is absent.
- **Item checks test only what the item adds (carried).** M1's script proves the libbet + RenegadeRush equalities and the `--log` equality for all three (tobu's PNG/`--dump-state`/`.sav` equality stays pinned by the `save-state` CHECKS bullet, not re-run); M4's script proves the colour legs only — earlier goals' ROM regressions stay in their own CHECKS bullets and the DONE gate, not re-run inside `g3-m4.sh`.
- **Release-prep check strengthened (carried).** Its old single grep (`## <manifest version>` in CHANGELOG.md) passes trivially today (## 0.2.0 exists) and after M9; it now also requires README to document `--save-state`, `--load-state`, F5, F9, `.sav`, colour and the game list (GOAL "Done means": README explains save states, what they do to the `.sav`, colour games, the game list).
- **[ux] items keep no check (carried).** The play is the check for the four [ux] items; if the loop later gates one, a local proof item replaces it then (as `m10-local` did for goal 2's M10).
- **No speed item (carried).** The slowest DONE-gate check is 4m (M7 logs), inside the 10m limit and proving a lot; no faster-check item added. Still holds: the 34m acceptance round splits into 67 checks, none past 4m.
- **CI regression item deleted, superseding the earlier "CI regression first" ruling (carried).** The disputed item's premise is false: the PR's red CI is account billing ("The job was not started because recent account payments have failed or your spending limit needs to be increased", runs 51580220901 / 51582913506 / 51583168488; wiki/CI Billing Failure.md) — only a person can fix it, the same category as the local-proof ruling's tag/push/merge; no code defect is evidenced (`g3-m1.sh` and `./verify.sh` both pass on a fresh clone of the merged tree, headless). Every local rewrite would only re-run checks that already exist ([devops]'s fresh-clone workflow proof, the `g3-m1` CHECKS bullet, M9's CI-legs proof), so the item is deleted as a duplicate of M9's local CI proof — GOAL.md's "CI also runs outcomes 1, 3, 4 and 7 headless" stays with M9 — and M2 is no longer held behind a human-only fix. The earlier ruling that the item "stays above M2 because M9 ships through CI and a red PR blocks the goal" no longer applies: a red billing run cannot block any build work, and the PR merges only after a person acts.
- **M7 cause refresh (carried; its tool-item half landed and QA-passed).** The M7 item's payload-gap cause is refreshed to the post-M4a fact — v3 already carries VRAM/WRAM banks, CRAM, SPD, VDMA (CHECKS `g3-m4a`); wiki/Save States' list is pre-M4a — its split==whole check and the M4b/M4c→M7 order are unchanged.
- **M4c `boot_regs-cgb` ruled away, item deleted (this run).** GOAL outcome 4's `misc/boot_regs-cgb` pass is unmeetable and contradicts GOAL's own pins, so the M4c item is deleted: `misc/boot_regs-cgb.gb` and `acceptance/boot_regs-dmgABC.gb` are both `$0143=0` with identical boot-relevant header fields (verified from the ROM bytes), GOAL fixes grey-mode start values to the current DMG set (dmgABC's, which the `dma-interrupts` DONE-gate bullet keeps passing) while boot_regs-cgb demands the CGB-compat set for that same `$0143=0` input, and a console choice / boot ROM are non-goals with no other distinguishing input GOAL allows. The CGB-compat boot values it wanted are already pinned by M4a's `cgb_boot` test; the M4 gate is discharged by `g3-m4a`/`g3-m4b` + the DONE gate's earlier-ROM regressions (a `g3-m4.sh` would only re-run those). This rules away a self-contradictory GOAL clause by derivation, not lowers it to our build's number; wiki/Mooneye Boot Regs records the verified trade-off.