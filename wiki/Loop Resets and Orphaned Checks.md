# Loop Resets and Orphaned Checks

- **Verified** (git reflog, `git log --all -- checks/t4_ux.py`, PLAN.md:54, NOTES.md): the loop's
  notes-only auto-resets orphan sessions' landing commits — 23 recorded instances where
  `checks/t4_ux.py` had landed, then was absent from a clean HEAD (`python3 checks/t4_ux.py`
  -> rc2 "No such file or directory"). The T4 behaviour itself was never the fault: every
  recovered copy ran green.
- **Verified** (this increment): recovery is plain git — `git show <orphan-sha>:checks/t4_ux.py
  > checks/t4_ux.py` from orphan 0a6e652, sha256
  9c5cbdeaccc84c5f6adb30257c1e35ef3b1c9091a78b76f162ca926c0d13c047 == the claimed hash; the
  restored script is green on HEAD ("t4-ux: ok — settle+parity, no strobe (1 clear), resize
  rebuild, help row, q clean", rc0) and `./verify.sh` stays green (rc0 "all checks passed").
- **Theory**: a notes-only reset keeps commits whose only change is NOTES.md/PLAN.md, so the
  restored file must be committed in the SAME commit as the NOTES entry describing it; any
  separate commit is orphaned again (this is the 24th instance being closed).
- Related: [[Terminal Graphics]] — the T4/kitty behaviour this script judges was verified green
  independently; the recurring defect is purely the script's landing, not the product.
- **Verified** (part-2, this increment): `checks/t5_ux.py` restored from orphan `01aa7ec`
  (sha256 `677617d9…532ac4c7` verified on the restored copy) with only its
  binary-selection defaults renamed `gb-cli` → `opengb`, guarded by
  `checks/test_t5_ux.py` (red on absence, green after) and committed together
  with its CHECKS.md `t5-ux` bullet and NOTES.md note; `python3 checks/t5_ux.py`
  green on HEAD. Dead end: the gate's plan-name lookup for the T5 heading fails
  ("no such check") even with the file/bullet present, while its successor
  `t5-ux` gate passes — registry behaviour, not a missing file.
- **Verified** (part-2 re-audit, commit ed28f27): whole-section scan of all 28 CHECKS.md
  retirements found no duplicates and exactly one defined successor each; the last two
  command-form entries (clean-exit, M8) were normalised to exact truncated plan names.
  All 10 gate-failures-2 gates pass combined; `./verify.sh` rc 0.
