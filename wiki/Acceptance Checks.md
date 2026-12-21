# Acceptance Checks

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
- **verified** (our build): `mem_timing.gb` currently reports
  `01:01  02:01  03:01` then `Failed 3 tests.`; the ROM's own strings contain
  `Passed all tests`, so acceptance-m4 asserts that as the last serial line
  plus no `^Failed` line. The passing text has not yet been seen from a
  passing run — **theory** until M4 lands.
- **verified** (REFERENCES.md / Mooneye zip contents): the zip has no
  `emulator-only/mbc3/`; acceptance-m3 therefore uses header-patched
  `roms/dmg-acid2.gb` copies (types `$0F`/`$10`/`$13`, header checksum
  recomputed) for `--info` names + no-panic only, and pins MBC3 banking
  behaviour with `cargo test -p gb-core --test mbc3` instead.
- **verified** (header dumps of the reference copies): Renegade Rush is
  type `$1B`, `$0149=$02` (8 KiB RAM); Tobu's `$0149` is read by
  acceptance-m7 and mapped `$02`→8192, `$03`→32768, `$04`→131072, `$05`→65536.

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
