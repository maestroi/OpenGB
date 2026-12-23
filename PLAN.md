# PLAN.md — OpenGB (`opengb`)

## Shape of the ladder (how the required order maps onto ACCEPTANCE.md)

- **Walking skeleton = M1a → M1b → M1.** The thinnest path through every module in
  ARCHITECTURE.md — `cartridge → cpu / mmu / ppu → gb` (gb-core) then `main` → `term` /
  `graphics` (the renamed CLI crate) — from a ROM on disk to what the user sees: M1a renames
  `gb-cli` to `opengb` and re-proves the headless end-to-end run (a 160×144 screenshot), M1b
  shows the same run in the terminal with the key map and status line, M1 completes
  ACCEPTANCE M1. The previous goal already built this stack as `gb-cli`, so the skeleton
  re-proves it under the new name rather than rebuilding the core from scratch.
- **MVP = M1.** A real program (`roms/libbet.gb`, and `dmg-acid2` pixel-identical headless)
  runs and is played in the intended frontend — the terminal. The first `[ux]` comes
  immediately after M1, not after the headless-only M1a.
- **Deepen correctness = M2–M6**, simplest ground truth first: MBC5/MBC3 banking against
  Mooneye's `emulator-only/` ROMs, then timer → DMA/interrupts → Blargg `mem_timing`, then
  battery `.sav` persistence, then pause/steady speed.
- **Real games = M7–M8** (Tobu Tobu Girl, then Renegade Rush), each fetched + `--info`
  first, then its reference screen, then play and save-survives-restart.
- **Polish and exact conformance last = M9** (errors + legacy regressions), **M10**
  (CI/docs/version bump), **Release prep**, then **M11** the release play. The milestones
  are not all done before a person can use the release.
- **Labels.** Every completing item carries the ACCEPTANCE.md milestone it delivers
  (`M4` completes ACCEPTANCE M4); steps on the way carry that milestone plus a letter
  (`M3a`, `M3b`, then `M3`). Items are never numbered in plan order. `[checks]`, `[devops]`
  and `[ux]` items serve no single milestone and carry no M label, except the final
  release play, which is **M11** (numbered after the last ACCEPTANCE milestone, M10).
- **Checks.** The `[checks]` increment builds `checks/acceptance-m1.sh` … `checks/acceptance-m10.sh`,
  one small script per ACCEPTANCE milestone; each exits 0 exactly when its milestone is
  met and none tests PLAN.md or the loop's own files. Milestone items are proven by
  running their own script; rung items use inline commands. An item's check tests only
  what that item adds — never another item's check (the DONE gate re-runs every check at
  the end). The pre-existing `checks/m1.sh` … `checks/m9.sh` are the previous goal's
  scripts under a different numbering (M1 = workspace build, M9 = old CI) and are not
  reused or re-run by this plan; do not wire them into `acceptance-m*.sh`.
- **Ruling (tags / releases / merges).** GOAL.md "Done means" and ACCEPTANCE M10 speak of
  a new release on a `v*` tag and a published GitHub Release. A person merges and pushes
  tags, so no check may require a tag, a merge or a published release. The release is
  proved locally instead: the release workflow exists, parses and declares its `v*` tag
  trigger and `opengb` asset, a fresh clone builds, and a local build with the manifest's
  version prints it. Any pre-existing CHECKS.md entry whose check needs a pushed tag,
  published release or merged PR is retired by the item that first encounters it
  (`- **<old>** retired (superseded by <new>): <why>` in CHECKS.md), not carried into this
  plan. The same local-proof ruling applies to ACCEPTANCE M10's CI wording.
- **Test data.** `roms/dmg-acid2.gb` + `roms/libbet.gb` are committed; `roms/tobu.gb`
  (sha1 `8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150`, Tangram Games credit in
  `roms/LICENSES.md`) is committed in M7a. Renegade Rush (sha1
  `16a3534909c8c932896ebd12a6745d334a6b3278`), the Mooneye zip (sha1
  `768e70e097b0f34a0fbde12bb46bcf58365696fb`) and Blargg's `mem_timing.gb` are
  download-only into git-ignored `test-roms/` from their REFERENCES.md URLs and are never
  committed; `.sav` files are never committed. `checks/fetch-mooneye.sh` (M2b) downloads
  and sha1-verifies the Mooneye zip; `checks/run-mooneye.sh` runs one or more Mooneye
  ROMs headless and exits 0 exactly when each one's serial bytes are the Fibonacci pass
  protocol `3, 5, 8, 13, 21, 34` (failure is `$42` six times). The exact final serial
  text of `mem_timing.gb` is recorded in `checks/acceptance-m4.sh` from a real run, not
  guessed.
- **UX groups.** `[ux]` after M1 (MVP in the terminal), after M6 (cartridges, timing,
  saves and pause complete — a fully usable product), and after M8 (both target games
  playable). M2–M4 are headless-only and get no `[ux]`. `[ux]` items have no shell
  check: the blind tester play and its report are the check.
- **Constraints.** Rust workspace `gb-core` (pure, no I/O, no unsafe) + the CLI crate
  renamed to `opengb`, no emulation crates. MBC3 clock registers hold what was written
  and never tick; sound, GBC/SGB, boot ROM and save states are non-goals.

## Items

- [!] M7b-2 Rework serial transfer handling as a whole in `gb-core/src/mmu.rs` (`Mmu::write`/`Mmu` IO handling for $FF01 SB / $FF02 SC) ticked from `gb-core/src/gb.rs`'s per-step interleave, as diagnosed in M7b-2b (not a guess and not `ppu.rs` rendering or MBC1 banking): a SC write with bit 7 set starts a transfer without immediately clearing SC bit 7, setting IF bit 3, or emitting `serial_out`; an internal-clock transfer (SC bit 0 = 1) completes after 4096 cycles by clearing SC bit 7 and setting IF bit 3, an external-clock transfer (SC bit 0 = 0, as Tobu's $01BC/$351E writes use) never auto-completes, and clearing SC bit 7 or re-arming SC cancels any pending completion; include the regression tests for internal completion timing, external-clock non-completion, and cancel/re-arm in the same increment (e.g. `gb-core/tests/serial_timing.rs`) so `verify.sh` passes, preserving dmg-acid2/libbet/Mooneye behaviour; headless screenshot then matches `screenshot1.bmp` from REFERENCES.md (wiki: Acceptance Checks — the `grey` conversion is verified; do not weaken the check to non-blank or re-record the golden) (check: `curl -fsSL -o /tmp/opencode/tobu-ref.bmp https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/screenshot1.bmp && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/tobu.png roms/tobu.gb && python3 -c "from PIL import Image; Image.open('/tmp/opencode/tobu-ref.bmp').convert('RGB').save('/tmp/opencode/tobu-ref.png')" && python3 checks/png.py grey /tmp/opencode/tobu-ref.png /tmp/opencode/tobu-ref-grey.png && python3 checks/png.py cmp /tmp/opencode/tobu.png /tmp/opencode/tobu-ref-grey.png | grep -q '^identical' && ./verify.sh`)
- [x] [devops] Release prep: README covers every user-facing feature of GOAL.md, CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code — TRY-IT.md still says `gb-cli`/`0.1.0` throughout (the old version-only check passed anyway, so it is strengthened here to prove the docs, not just the version heading) (check: `v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1) && grep -q "^## $v\$" CHANGELOG.md && ! grep -q 'gb-cli' README.md TRY-IT.md ARCHITECTURE.md && grep -q "opengb $v" TRY-IT.md && grep -qi 'MBC5' README.md`)
- [x] fix: Tobu input timing — premise of the original item was false (wiki: Tobu Tobu Girl): the game's `enterLogos` never polls the joypad and its first poll is `enterIntro`'s `CLICKED(J_START)` at frame 709 of this build, so a press released at frame 700 cannot register on a correct emulator; lead re-verified fresh 2026-12-23 that holding Start 400–750 differs by 20459 px and pressing 1600–1700 on the drawn title differs by 13569 px from no-input. No emulator change is expected — this pins that input takes effect as soon as the game polls (intro/title), using a scratch ROM copy so no `.sav` lands in `roms/` (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/fx-tobu && cp roms/tobu.gb /tmp/opencode/fx-tobu/tobu.gb && printf '400 0x0008\n750 0x0000\n' > /tmp/opencode/fx-tobu/intro.txt && printf '1600 0x0008\n1700 0x0000\n' > /tmp/opencode/fx-tobu/title.txt && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 1000 --input /tmp/opencode/fx-tobu/intro.txt --screenshot /tmp/opencode/fx-tobu/intro.png /tmp/opencode/fx-tobu/tobu.gb && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 1000 --screenshot /tmp/opencode/fx-tobu/noinput1000.png /tmp/opencode/fx-tobu/tobu.gb && ! cmp -s /tmp/opencode/fx-tobu/intro.png /tmp/opencode/fx-tobu/noinput1000.png && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 2000 --input /tmp/opencode/fx-tobu/title.txt --screenshot /tmp/opencode/fx-tobu/title.png /tmp/opencode/fx-tobu/tobu.gb && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 2000 --screenshot /tmp/opencode/fx-tobu/noinput2000.png /tmp/opencode/fx-tobu/tobu.gb && ! cmp -s /tmp/opencode/fx-tobu/title.png /tmp/opencode/fx-tobu/noinput2000.png`)
- [x] regression [ci]: GitHub CI fails on the pushed branch: workflow "CI" failure (https://github.com/maestroi/QwenGB/actions/runs/51193697312), on the pull request: the branch merged with the default branch, so merge origin's default branch in to reproduce: failed job "verify" step "Run ./verify.sh"; workflow "CI" failure (https://github.com/maestroi/QwenGB/actions/runs/51193686364): failed job "verify" step "Run ./verify.sh". The failed steps' log is in .git/openloop-ci-failed.log (if present): read it first. Read the workflow file, then reproduce the failing step locally the way the runner runs it (a fresh clone in a temp dir, no terminal: stdin from /dev/null, `setsid`, no TERM; only the tools the workflow installs) and fix the cause in the code or tests; never weaken or skip the check in the workflow. (check: `/home/openloop/.local/bin/openloop ci`)
- [x] fix: pin Renegade Rush terminal Start delivery with the correct `openloop play` key name — premise of the original item was false (wiki: Renegade Rush): `key Return` is delivered as the literal letters R-e-t-u-r-n (none mapped), so that check was byte-identical on a correct build by construction; `key Enter` arrives as `Enter kind=Press` and changes the title screen (lead re-verified 2026-12-23: same script with `key Enter`, `play: 10 steps passed`, captures DIFFER). No emulator change is expected — this pins that Enter (Start) in the terminal frontend reaches the game as it already does headless (GOAL outcome 4, ACCEPTANCE M8, PLAN-archive M8a/M8b [x]) (check: `cargo build --release -p opengb && rm -f /tmp/opencode/rr-fix-a.txt /tmp/opencode/rr-fix-b.txt && (printf '%s\n' 'wait 10s RUSH' 'sleep 12' 'screen /tmp/opencode/rr-fix-a.txt' 'key x' 'sleep 2' 'key Enter' 'sleep 2' 'screen /tmp/opencode/rr-fix-b.txt' 'key Escape' 'ended 6s 0' | timeout 120 /home/openloop/.local/bin/openloop play --size 100x40 -- ./target/release/opengb test-roms/RenegadeRush.gb) && ! cmp -s /tmp/opencode/rr-fix-a.txt /tmp/opencode/rr-fix-b.txt`)
- [x] M11 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects

- [x] [checks] Retire/repoint the M7b-2 done-gate check: do not restore the 600-frame `identical` demand — Tobu is on its logo at 600 frames (DIFF 12308) and the title only appears ~1916 frames (wiki: State of M7; DIRECTION ruling 14; the serial fix already landed and `serial-timing` is green) — instead add a `- **<old>** retired (superseded by <new>): <why, quoting the phase evidence>` entry in CHECKS.md for the M7b-2 600-frame check superseded by `serial-timing` and the 1916-frame leg in `checks/acceptance-m7.sh`, leaving the `- [!]` M7b-2 line itself unedited (check: `grep -q 'M7b-2.*retired (superseded by' CHECKS.md && cargo test -q -p gb-core --test serial_timing --test serial`)
- [ ] [checks] Retire/repoint the headless done-gate checks (M3a, M3b, M5a, M5b, M7a): do not restore a `gb-cli` crate or alias — GOAL.md says "The command is now `opengb` ... `gb-cli` is not kept as a second name" — instead add a `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` entry in CHECKS.md for each `cargo run -q -p gb-cli` form (3-frame stack, 60-frame acid2 non-blank, 01-special serial, all-11 individuals, `--log` first line) superseded respectively by the active `stack-end-to-end`, `ppu-reference`, `serial-special`, `individual-all` and `log-format` checks, and confirm the `opengb` forms pass together without weakening any of them (check: `cargo run -q -p opengb -- --headless --frames 60 --screenshot /tmp/opencode/m3b.png roms/dmg-acid2.gb && ! python3 checks/png.py /tmp/opencode/m3b.png | grep -q '^blank' && ./checks/fetch-test-roms.sh && cargo test -q -p opengb --test individual && cargo test -q -p opengb --test log_flag`)
- [ ] [checks] Retire/repoint the terminal/graphics done-gate checks (t6-kitty, T1, T3 kitty/sixel/iTerm, T2, T4-a/b/c, M8a, M8, clean exit, Libbet arrows): replace the `cargo run -q -p gb-cli` play legs and the old-numbering `./checks/m8.sh` leg with the release `opengb` binary and the current `checks/acceptance-m8.sh` / CHECKS equivalents (`t6-kitty`, `t6-kitty-picture`, `kitty-graphics`, `gfx-alt`, `t2-sizes`, `t4-strobe`, `libbet-title`, `m8-renegade-play`), recording each retirement in CHECKS.md per the headless increment's rule and the PLAN shape note that `checks/m1.sh`–`m9.sh` are the previous goal's scripts, not reused; no emulator change is expected — the diagnoses are already in NOTES.md (check: `python3 checks/t6_kitty.py && cargo test -q -p opengb --test kitty_graphics --test gfx_alt --test t2_sizes && cargo test -q -p gb-core --test libbet_title && ./checks/acceptance-m8.sh`)
- [ ] [checks] Retire/repoint the Tobu done-gate checks (M7b-1, M7-move, M7-dash-cardinal, M7-dash-diagonal, M7-high-score): use the already-recorded serial-timing diagnosis in NOTES.md (no repeated investigation) and the current `checks/acceptance-m7.sh` plus `tobu_move`/`tobu_dash`/`tobu_dashdiag`/`tobu_highscore` CHECKS equivalents as the proof for each, retiring the stale pre-rename forms in CHECKS.md; together with the increments above this discharges all 27 checks named in the original regression item, each either retired with a named passing successor or repointed to `opengb` and passing, with no product change back to `gb-cli` (check: `./checks/acceptance-m7.sh && cargo test -q -p opengb --test tobu_move --test tobu_dash --test tobu_dashdiag --test tobu_highscore`)
