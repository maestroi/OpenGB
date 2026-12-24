# DIRECTION.md

**Focus:** Land M4c — the goal's M4 gate: Mooneye `misc/boot_regs-cgb.gb`
(from the REFERENCES.md zip via `checks/fetch-mooneye.sh`) passes headless
with the serial pass bytes 3, 5, 8, 13, 21, 34 (`checks/run-mooneye.sh`),
and `checks/g3-m4.sh` + its CHECKS.md bullet run every M4 leg — cgb-acid2
screenshot vs reference.png via `checks/png.py`, colour `--screenshot`,
`interrupt_time` normal+double, `boot_regs-cgb` — without re-running earlier
goals' ROM regressions: `./checks/g3-m4.sh`. Terminal legs go through
`openloop play` (waits for text, never fixed sleeps).

**Parked:** M5+ until the M4 gate lands (GOAL order: colour hardware before
Geometrix/µCity; M7's payload depends on M4b/M4c fields). No new
fix/re-verify/[ux] items — three unchecked [ux] items exist. Do not chase
GitHub CI red: account billing, person-only (CI ruling). No speed item:
slowest recorded check 4m < 10m limit.

**Watch:** M4 as one increment timed out at 1h; the M4a/b/c split landed in
36m — keep every M4 leg small. Terminal colour is not landed (wiki/CGB
Colour: terminal paths still read the shade framebuffer) — the [ux]
Colour-play item is where it must show. M7's real risk stays the colour
state payload (palette-index/BCPS–OBPD access state, SVBK), not measurement
phase (M7 ruling; wiki/State of M7). Keep using `tools/stateinfo` (33 calls
/7 sessions) for state decoding, not new heredocs.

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
- **No plan change, no new tool (this run).** All 120 recorded checks pass / 0 fail and the three never-run checks are archived `- [x]` items (M1a skeleton, devops pipeline, `.state` ignore fix) whose outputs planning does not need, so nothing was re-run and PLAN.md stands as it is. The repeated ad-hoc `python3`/`python3 -` calls sit on jobs existing helpers already do — `tools/stateinfo` (states, and it IS the tool being used), `openloop firstdiff` (logs), `checks/png.py` (screenshots), `tools/disasm` (ROMs) — so no tool item.