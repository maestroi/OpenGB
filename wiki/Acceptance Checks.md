# Acceptance Checks

- **verified** (our build): the five pre-rename headless `gb-cli` done-gate
  forms (M3a 3-frame, M3b 60-frame non-blank, M5a 01-special serial, M5b
  all-11 individuals, M7a `--log` first line) are retired in CHECKS.md,
  superseded respectively by `stack-end-to-end`, `ppu-reference`,
  `serial-special`, `individual-all` and `log-format` — GOAL.md: "The
  command is now `opengb` … `gb-cli` is not kept as a second name", and no
  `gb-cli` package exists in the workspace. All five successors were run
  directly and passed (3-frame Pillow 160×144; `ppu_reference` 1 passed,
  exact 600-frame cmp; 01-special `Passed`; `individual` 11 passed;
  `log_flag` 2 passed), plus the PLAN check verbatim (rc 0). Related:
  [[Rename gb-cli to opengb]].
- **verified** (our build): the five terminal/graphics `gb-cli` done-gate
  forms (T1 `t1_term`, T3 kitty, T3 sixel/iTerm, T2 `t2_sizes`, T4-a
  `t4_strobe`) are likewise retired in CHECKS.md, superseded respectively
  by `t1-term`, `kitty-graphics`, `gfx-alt`, `t2-sizes` and `t4-strobe`
  (same GOAL.md rename ruling). Re-run together 2026-12-23 for the part-1
  regression: `t1_term` 2, `kitty_graphics` 1, `gfx_alt` 3, `t2_sizes` 3
  and `t4_kitty -- t4_strobe` 1 passed; the literal `gb-cli` gate names
  still fail with "package(s) `gb-cli` not found" by construction.
- **verified** (M10, 2026-12-22): `acceptance-m10.sh` proves CI/docs/release
  readiness locally only — workflows parse (PyYAML), `release.yml` declares a
  `v*` tag trigger + `opengb` asset, `ci.yml` greps for `fetch-mooneye`,
  `run-mooneye`, `mem_timing` and `fetch-test-roms`, the manifest version is a
  minor bump from 0.1.0 (`0.2.0`, printed by a fresh-clone build's
  `--version`), and CHANGELOG/README cover MBC3/MBC5, battery `.sav`, pause
  and timing. CI runs `mem_timing` via `./checks/acceptance-m4.sh` (downloads
  `mem_timing.gb` from its REFERENCES.md URL when missing; Mooneye via
  `acceptance-m2.sh` / `fetch-mooneye.sh`).
- **verified** (our build): `opengb/tests/version_bump.rs` asserts
  `--version` prints exactly `opengb 0.2.0`; seen red on 0.1.0 before the
  `Cargo.toml` bump.
- **verified** (our build, T7): `ci.yml` `on.push` is `branches: [main]`
  with `pull_request` kept and all 12+ `verify` steps unchanged; the PLAN
  YAML-assert check was red before the edit (bare `push:` → `None`) and
  rc 0 after. `release.yml` still triggers only on `v*` tags.

`checks/acceptance-m1.sh` … `acceptance-m10.sh` prove ACCEPTANCE M1–M10.
Each builds `cargo build --release -p opengb` and fetches its own ROMs from
REFERENCES.md URLs into git-ignored `test-roms/`; none tests PLAN.md or the
loop's files. Shared helpers: `checks/fetch-mooneye.sh` (sha1-verified Mooneye
zip, top folder flattened so `test-roms/mooneye/acceptance/` exists) and
`checks/run-mooneye.sh` (exit 0 exactly when every ROM's raw `--serial`
bytes are `[3, 5, 8, 13, 21, 34]`).

## Verified facts
- **verified** (our build, via a temporary `opengb` alias for the current
  `gb-cli`): `run-mooneye.sh` PASSes `emulator-only/mbc1/rom_1Mb.gb` and
  FAILs `acceptance/timer/tim00.gb` with bytes `66 66 66 66 66 66`, rc 1.
  Mooneye pass/fail protocol per REFERENCES.md (Fibonacci vs `$42`).
- **verified** (our build): `mem_timing.gb` now reports `Passed all tests`
  as its last serial line and no `^Failed` line (`./checks/acceptance-m4.sh`
  rc 0, 2026-12-22). The earlier `Failed 3 tests.` state was the M4 defect,
  since fixed.
- **verified** (REFERENCES.md / Mooneye zip contents): the zip has no
  `emulator-only/mbc3/`; acceptance-m3 therefore uses header-patched
  `roms/dmg-acid2.gb` copies (types `$0F`/`$10`/`$13`, header checksum
  recomputed) for `--info` names + no-panic only, and pins MBC3 banking
  behaviour with `cargo test -p gb-core --test mbc3` instead.
- **verified** (Pillow dump of the downloaded `screenshots/title.png` and a
  600-frame gb-cli screenshot of sha1-verified RenegadeRush.gb): the
  reference is 320×288 in the 4-colour DMG palette
  ((8,24,32),(52,104,86),(136,192,112),(224,248,208)), every 2×2 block
  uniform — an exact 2× nearest-neighbour upscale of the native frame.
  `checks/png.py down2` halves it (non-uniform block or odd size → rc 1,
  no output) mapping colours to nearest 0/85/170/255 grayscale; the
  downscaled reference then compares `identical` (rc 0) against the
  current build's 160×144 screenshot, and `DIFF 1 pixel` (rc 1) after
  flipping one pixel. Tobu's `screenshot1.bmp` is also 160×144 but in the
  same DMG colour palette, so acceptance-m7 needs `checks/png.py grey`
  (1:1 colour→nearest-shade) before `png.py cmp` — verified identical
  against an independently computed mapping of the real BMP; the leg is
  red today only because the current build draws Tobu all-white (M7b's
  emulator work), not on the mapping.
- **verified** (header dumps of the reference copies): Renegade Rush is
  type `$1B`, `$0149=$02` (8 KiB RAM); Tobu's `$0149` is read by
  acceptance-m7 and mapped `$02`→8192, `$03`→32768, `$04`→131072, `$05`→65536.

- **verified** (our build): `t4_strobe` failed because its settle lands on
  Libbet's boot/copyright phase (static, Start ignored there) and one Enter
  was judged there; the test now waits for the picture to leave the settled
  phase before judging Enter. A one-step-per-draw loop also runs game time
  slower than real time when a kitty draw takes ~50 ms — an attempted
  catch-up broke t6_kitty's images==frames invariant, so it was reverted
  here; the M6 catch-up fix redoes it via `catch_up_frames` (see below).
- **verified** (our build): `opengb/tests/pacing.rs` pins `catch_up_frames`
  (ahead: 0 steps; on schedule: 1; 32 ms late at 16 ms/frame: 3 steps;
  50 ms slow draw: 4 steps, next deadline +14 ms; 160 ms stall: 11 steps),
  `schedule_next` for the paused repaint only (behind resyncs, since game
  time is frozen while paused), and the `hold_expired` frame floor
  (`MIN_HOLD_FRAMES`). `play_loop_inner` steps `Gb` once per elapsed
  interval and draws only the latest frame. acceptance-m6 runs pacing.

## Open gaps in the checks (strengthen in their increments)
- **theory**: acceptance-m7/m8 scripted play uses two Enters then a Right
  press and requires only a screen change — dashing, title-menu choices and
  "high score shown after restart" are not yet pinned by screen evidence.
  The `.sav` leg checks existence/size only, not that saved content loads.
- **theory**: acceptance-m6 picture-unchanged leg compares the first 72
  half-block rows, i.e. the 160×80 scale-1 layout of the previous goal's
  checks; revisit if the terminal layout changes.
- **ruled out**: reusing `checks/m1.sh`…`m9.sh` inside acceptance scripts —
  their numbering is the previous goal's (M1 = workspace build, M9 = old
  CI); PLAN.md says they are not reused or re-run.

- **verified** (our build): `checks/acceptance-m4.sh` now tests only what M4
  adds — Blargg `mem_timing.gb` last serial line `Passed all tests` and no
  `^Failed` line. The M4a/M4b Mooneye fetch and re-runs were removed (the
  DONE gate re-runs those checked items); the PLAN grep check passes and
  `./checks/acceptance-m4.sh` still exits 1 on the current build with
  `01:01 02:01 03:01` / `Failed 3 tests.`, so the leg is red for the real
  `mem_timing` timing defect, not on Mooneye.

- **verified (our build)**: `set -e` trap in functions — a trailing `grep -qi panic && { exit 1; }` as a function's last statement returns 1 on the passing (no-match) path and `set -e` exits the caller silently; `checks/acceptance-m9.sh:bad()` did this until fixed to an `if …; then …; fi` guard (2026-12-22, `./checks/acceptance-m9.sh` then rc=0 `m9: ok`). Top-level `grep && { }` guards are safe (non-final `&&`-list commands are exempt from `set -e`).
- **verified** (our build): `openloop gate '<plan name>'` does not run the
  old `gb-cli` command — it checks CHECKS.md retirements globally and then
  the acceptance checks. A retirement only counts when it is exactly
  `- **<exact truncated plan name>** retired (superseded by `<ONE active
  check>`): <why>`; two successors, an ellipsized command, or a prose
  `<old>` all leave the old check running. All 12 such entries were fixed
  2026-12-23 (`tools/fix_retirements.py`) and all 10 part-1 gates then
  printed `gate: every acceptance check passes`. The remaining 8
  command-form part-1 entries (M3a, M5a, M5b, T1, both T3s, T2, T4-a) and
  two two-successor prose mentions (M8a naming `t1-ux`, Libbet-arrows
  naming `t4-ux`) were normalised to the exact gate-failures-1 headings
  with one successor each 2026-12-23; no duplicate old-names found, and
  the gate + `./verify.sh` again printed `gate: every acceptance check passes` / `verify.sh: all checks passed.`
- **ruled out** (our build, 2026-12-23): `lookshape.py 64` on a Libbet
  play capture cannot pass on the current product — the floor scene has no
  >=64-row shape even in perfect form: `openloop look` on the headless
  4-shade floor PNG (`--headless --frames 1200 --input` Start@600) reports
  tallest `160x51` (y=39..89; colours #aaaaaa 9587 / #000000 6354 /
  #ffffff 5109 / #555555 1990) and lookshape-64 rc 1 (lookshape 14 passes,
  2 shapes). Live `openloop play --size 160x80 --pace 0` on the release
  build failed lookshape-64 on 4 boots (2-colour captures ~5000 black px,
  strips only; 3/4 boots walled — rest==roll, the seeded-floor `Up`
  flakiness m8.sh documents) and on title/+6s phases; the recorded M8 gate
  failure at b564dd5 (no source change since) is the same
  `./checks/m8.sh` -> "lookshape: no shape at least 64 rows tall". The old
  green (a195c5e, 2026-12-18, pre-rename gb-cli) captured a dense
  `160x128` shape (9859 black px); the current `look` on that old capture
  still passes, so the harness is unchanged — the product's floor scene
  changed (ppu.rs untouched since a195c5e). A part-3 `m10-local` bullet
  quoting lookshape-64 therefore cannot be written to pass; NOT worked
  around (premise-false stop, evidence in NOTES.md). Re-verified on the
  lead-kept re-spec 2026-12-23: the gate's exact sequence (`wait LIBBET`
  matches the status line from f0, so its single Enter lands in the
  copyright/dark phase and only advances screens), an Enter on the
  responsive title, and a five-Enter run all leave captures at lookshape-64
  rc 1 (play-scene tallest `82x13`; headless floor component `160x48`
  y=40..87; title ~14 rows) — no boot phase reaches a >=64-row shape.
  Re-verified again 2026-12-23 (item kept verbatim): a fresh clone with
  only gb-cli->opengb swapped runs the gate's exact play script green
  (`play: 10 steps passed`, rest!=roll) yet lookshape-64 rc 1 (capture
  2-colour, tallest `14x14`/`160x2` strips), and the headless Start@600
  floor reproduces the same 4-shade counts (9587/6354/5109/1990) with
  tallest `160x51`, rc 1.
  Resolved 2026-12-23 (lead re-spec, `m10-local`): the M10 picture leg is
  no longer lookshape-64 — `checks/m10_local.sh` plays the fresh-clone
  release `opengb` at t6 floor-entry timing (sleep 9, Enter, sleep 12) and
  judges the capture with a t6-style structural floor judge
  (`checks/m10_local.py`, unit-locked by `checks/test_m10_local.py`):
  white field, >=90 non-white rows, >=36 rows with >=64 black px (the
  floor's ladder/track band), differs from the title capture. Measured on
  the current build across three boots: floor capture 98-111 rows /
  45-49 ladder rows, all
  four rolls differ from rest; the title capture fails the judge
  (#000000 background), deliberately-wrong input rc 1. The half-block
  rendering is 2-colour (grays snapped), so the old 4-shade t6 judge
  itself cannot apply to a plain `openloop play` capture.
  Audit of the other two part-3 names: M7-move (CHECKS.md:351) and M8
  (:376) retirements are already exact plan-name, one-successor. Related:
  [[Terminal Layout]], [[Loop Resets and Orphaned Checks]].
- **verified** (2026-12-24, speed fix): `checks/m10_local.sh` no longer
  re-runs `./checks/acceptance-m10.sh` — that proof lives in `ci-local`
  (which the DONE gate runs anyway), so the gate builds the fresh clone
  once, not twice. All m10-local assertions of its own kept (fresh-clone
  release binary, play/key/picture legs, `m10-local: ok`); the check ran
  green end-to-end on the committed tree (`play: 20 steps passed`, 109
  non-white rows, rolled=r1, rc 0) and is script-shape locked by
  `checks/test_m10_local_script.py` (4 tests).
- **verified** (our build): PLAN.md line 75's gate check quoted M3b with a `'\''` apostrophe escape, fragile under the loop's `sh` extraction (`sh: Syntax error: "(" unexpected`) even though bash parsed it; double-quoting that one name gives the identical argv, `sh -n`/`bash -n` both OK, and `sh` running the gate part prints `gate: every acceptance check passes`. The CHECKS.md part-1 retirements themselves (34a5feb) were already exact-name, one-successor, duplicate-free on re-audit.
- **verified** (our build): `checks/t4_ux.py` parity used image index+1 as a headless frame count — wrong under catch-up pacing (dropped draws), failing at 97.7% under load (gate-failures-1, commit 1cfe9f6) while passing quietly. Fixed: `settle()` returns the last non-blank repeating image (unit-locked by `checks/test_t4_ux.py`, red first), parity proves headless 120/162/238 mutually identical (static from ~115f; 120 vs 162 `identical`, 110 `DIFF 148`) and requires the last image to equal that static phase exactly. `python3 checks/t4_ux.py` → `t4-ux: ok … static=True`.
