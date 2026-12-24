# CI Billing Failure

The 2026-12-24 goal-3 branch's red CI is an account billing failure, not a
code regression. Related: [[Acceptance Checks]], [[Save States]].

- **verified**: every run on branch `openloop/2026-12-24-opengb-…` failed at
  job start, never running a step. `gh run view 51580220901` (the run the
  regression item cites), `51582913506` (DIRECTION.md's) and `51583168488`
  (latest HEAD 61e96f2) each report `verify in 7s` / `8s` with annotation
  "The job was not started because recent account payments have failed or
  your spending limit needs to be increased" (GitHub billing, account-level —
  only a person can fix it; same category as the local-proof ruling).
- **ruled out** as cause: the new `Outcome 1 (goal 3 M1)` step
  (`./checks/g3-m1.sh`, added by the M1 commit) — reproduced on a fresh clone
  of PR HEAD with origin/main merged (merge a no-op; main is already an
  ancestor), headless (`setsid`, stdin `/dev/null`, no TERM): rc=0,
  `g3-m1: tobu/libbet/RenegadeRush split==whole ok`, `g3-m1: ok`. Our build:
  the step passes on the merged tree, so no code defect is evidenced.
- **verified**: the last run that actually executed on a pull_request
  (51559666811, previous branch, 7m5s) was `success` — CI was green before
  the billing failure began.
- **theory**: `openloop ci` (the item's check) stays red until the account
  billing is fixed and a new run completes; no code change can turn it green
  while jobs are not started.