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

- [x] M6a Pause: `p` pauses and resumes; while paused the status line says `PAUSED` and the picture stays on screen; the status line lists every key, including `p` (check: `cargo build --release -p opengb && printf 'wait LIBBET\nsleep 2\nscreen /tmp/opencode/m6a.before.txt\nkey p\nsleep 1\nscreen /tmp/opencode/m6a.paused.txt\nkey p\nsleep 1\nscreen /tmp/opencode/m6a.resumed.txt\nkey q\nended\n' | openloop play --size 160x80 -- ./target/release/opengb roms/libbet.gb && grep -q PAUSED /tmp/opencode/m6a.paused.txt && sed -n '73p' /tmp/opencode/m6a.before.txt | grep -qi pause && head -72 /tmp/opencode/m6a.before.txt > /tmp/opencode/m6a.before.pic && head -72 /tmp/opencode/m6a.paused.txt > /tmp/opencode/m6a.paused.pic && cmp -s /tmp/opencode/m6a.before.pic /tmp/opencode/m6a.paused.pic`)
- [x] fix: play loop drops game time when a draw is slow — `opengb/src/term.rs` steps `Gb` once per loop iteration and `schedule_next` clamps a behind-schedule deadline to now, so a ~50 ms draw advances one frame in ~50 ms instead of ~3 and the game drifts behind wall clock, contrary to GOAL M6 ("one minute of play is one minute of game time"); add a `catch_up_frames` helper in `opengb/src/term.rs`, step `Gb` once per elapsed `frame_dur` interval and draw only the latest frame (drop drawn frames, never game time), and replace the behind-schedule resync test in `opengb/tests/pacing.rs` with catch-up assertions (wiki: Acceptance Checks, "one-step-per-draw loop runs game time slower than real time") (check: `cargo test -q -p opengb --test pacing && grep -q 'catch_up_frames' opengb/src/term.rs && grep -q 'catch_up_frames' opengb/tests/pacing.rs && ! grep -q 'no catch-up burst' opengb/tests/pacing.rs`)
- [x] M6 Pause and steady speed: `p` pauses/resumes with the status line showing `PAUSED` and the picture held (M6a), and the game runs at the Game Boy's own speed (~59.7 frames a second) without drifting — one minute of play is one minute of game time, dropping drawn frames when the terminal is slow, never slowing the game (check: `cargo test -q -p opengb --test pacing`)
- [x] [ux] After M6: a tester, blind to the author's notes, plays `roms/libbet.gb` in the terminal like a person — pauses with `p` and resumes, checks the status line names every key, quits and restarts, and judges whether the speed feels steady and the pause behaves like a person expects from this kind of product, reporting what is off (no shell check: the blind play and report are the check)
- [x] M7a Tobu Tobu Girl fetched: commit `roms/tobu.gb` (sha1-verified, Tangram Games credit in `roms/LICENSES.md`); `--info` prints `TOBU`, `MBC1+RAM+BATTERY`, 256 KB (check: `printf '%s  %s\n' '8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150' roms/tobu.gb | sha1sum -c - && cargo build --release -p opengb && ./target/release/opengb --info roms/tobu.gb | grep -q 'title: TOBU' && ./target/release/opengb --info roms/tobu.gb | grep -q 'type: MBC1+RAM+BATTERY' && ./target/release/opengb --info roms/tobu.gb | grep -q 'rom: 256 KiB'`)
- [x] M7b-1 Diagnose the Tobu white title screen: NOTES.md records no root cause (only a 2026-12-21 guess, "blank picture likely MBC1 banking"), so use the existing `--log` and `--headless --screenshot` probes at 60/300/600 frames with `checks/png.py shades` to classify the first failing stage — CPU stuck/halted, MBC1 bank switch in `gb-core/src/mmu.rs`, LCD/VRAM/OAM never populated, or rendering in `gb-core/src/ppu.rs` — and record the classification and probe evidence with this increment; change no emulator behaviour and do not weaken the M7b check to non-blank or re-record the golden (check: `cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/tobu-diag.png roms/tobu.gb && ./target/release/opengb --headless --frames 600 --log /tmp/opencode/tobu-diag.log roms/tobu.gb && test -s /tmp/opencode/tobu-diag.log && python3 checks/png.py shades /tmp/opencode/tobu-diag.png | grep -q 'shades: 1'`)
- [x] M7b-2a Headless state-dump probe for the Tobu diagnosis: `gb-core/src/mmu.rs` gains `Mmu::debug_state()` reporting `pc`, `halted`, `ime`, `lcdc`, `ly`, `stat`, `vram_nonzero`, `oam_nonzero`, `rom_bank`, `rom_bank_hi` and `mode1` through the existing `Mmu` accessors (no behaviour change), `opengb/src/main.rs` headless mode gains `--dump-state PATH` writing that report after the requested frames, and `gb-core/tests/dump_state.rs` covers a synthetic cart (check: `cargo test -q -p gb-core --test dump_state && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --dump-state /tmp/opencode/tobu-dump.txt roms/tobu.gb && grep -q '^pc=' /tmp/opencode/tobu-dump.txt && grep -q '^halted=' /tmp/opencode/tobu-dump.txt && grep -q '^ime=' /tmp/opencode/tobu-dump.txt && grep -q '^lcdc=' /tmp/opencode/tobu-dump.txt && grep -q '^ly=' /tmp/opencode/tobu-dump.txt && grep -q '^stat=' /tmp/opencode/tobu-dump.txt && grep -q '^vram_nonzero=' /tmp/opencode/tobu-dump.txt && grep -q '^oam_nonzero=' /tmp/opencode/tobu-dump.txt && grep -q '^rom_bank=' /tmp/opencode/tobu-dump.txt && grep -q '^rom_bank_hi=' /tmp/opencode/tobu-dump.txt && grep -q '^mode1=' /tmp/opencode/tobu-dump.txt && ./verify.sh`)
- [ ] M7b-2b Re-run the M7b-1 Tobu diagnosis (its commit flipped only PLAN.md, so NOTES.md still has no classification): use `--dump-state` at 60/300/600 frames, `--headless --log` and `checks/png.py shades` to name the first failing stage — CPU halted/stuck, MBC1 bank switch in `gb-core/src/mmu.rs`, LCD/VRAM/OAM never populated, or rendering in `gb-core/src/ppu.rs` — record the classification and the quoted probe values in NOTES.md under `M7b-2b diagnosis` and in `wiki/Tobu Tobu Girl.md` naming the exact function M7b-2 must fix; change no emulator behaviour and do not weaken the M7b check to non-blank or re-record the golden (check: `cargo build --release -p opengb && ./target/release/opengb --headless --frames 60 --dump-state /tmp/opencode/tobu-dump-60.txt roms/tobu.gb && ./target/release/opengb --headless --frames 300 --dump-state /tmp/opencode/tobu-dump-300.txt roms/tobu.gb && ./target/release/opengb --headless --frames 600 --dump-state /tmp/opencode/tobu-dump-600.txt roms/tobu.gb && ./target/release/opengb --headless --frames 600 --log /tmp/opencode/tobu-diag.log roms/tobu.gb && test -s /tmp/opencode/tobu-diag.log && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/tobu-diag.png roms/tobu.gb && python3 checks/png.py shades /tmp/opencode/tobu-diag.png | grep -q 'shades: 1' && grep -q 'M7b-2b diagnosis' NOTES.md && grep -q 'tobu-dump-600' 'wiki/Tobu Tobu Girl.md' && grep -qiE 'first failing stage:.*(ppu|mmu|cpu|gb)\.rs' 'wiki/Tobu Tobu Girl.md' && ./verify.sh`)
- [ ] M7b-2 Fix the Tobu title screen in the module M7b-1 identifies (`gb-core/src/ppu.rs` rendering, `gb-core/src/mmu.rs` MBC1 banking, or `gb-core/src/gb.rs`/`gb-core/src/cpu.rs` halt/interrupt, as diagnosed — not a guess), with the regression test and its fix in the same increment so `verify.sh` passes, preserving dmg-acid2/libbet/Mooneye behaviour; headless screenshot then matches `screenshot1.bmp` from REFERENCES.md (wiki: Acceptance Checks — the `grey` conversion is verified; do not weaken the check to non-blank or re-record the golden) (check: `curl -fsSL -o /tmp/opencode/tobu-ref.bmp https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/screenshot1.bmp && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/tobu.png roms/tobu.gb && python3 -c "from PIL import Image; Image.open('/tmp/opencode/tobu-ref.bmp').convert('RGB').save('/tmp/opencode/tobu-ref.png')" && python3 checks/png.py grey /tmp/opencode/tobu-ref.png /tmp/opencode/tobu-ref-grey.png && python3 checks/png.py cmp /tmp/opencode/tobu.png /tmp/opencode/tobu-ref-grey.png | grep -q '^identical'`)
- [ ] M7 Tobu Tobu Girl playable: title and play screens match the reference, Left/Right move and the dash button plus a direction dashes in 8 directions, and a high score set in one run is still shown after quitting and starting it again via the `.sav` file (check: `./checks/acceptance-m7.sh`)
- [ ] [ux] After M7: a tester, blind to the author's notes, plays Tobu Tobu Girl in the terminal like a person — reaches the title, starts a level, moves and dashes, quits and restarts to see whether a saved high score survived — and judges whether it feels like the arcade platformer it should be, reporting what is off (no shell check: the blind play and report are the check)
- [ ] M8a Renegade Rush fetched: download `RenegadeRush.gb` sha1-verified into git-ignored `test-roms/` (never committed); `--info` prints `RENEGADERUSH`, `MBC5+RAM+BATTERY`, 64 KB (check: `printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - && cargo build --release -p opengb && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'title: RENEGADERUSH' && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'type: MBC5+RAM+BATTERY' && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'rom: 64 KiB'`)
- [ ] M8b Renegade Rush title screen: headless screenshot matches `screenshots/title.png` from REFERENCES.md (check: `curl -fsSL -o /tmp/opencode/renegade-title.png https://raw.githubusercontent.com/QuinnPainter/Renegade-Rush/main/screenshots/title.png && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/renegade.png test-roms/RenegadeRush.gb && python3 checks/png.py down2 /tmp/opencode/renegade-title.png /tmp/opencode/renegade-title-160.png && python3 checks/png.py cmp /tmp/opencode/renegade.png /tmp/opencode/renegade-title-160.png | grep -q '^identical'`)
- [ ] M8 Renegade Rush playable: title screen matches the reference, a game can be started and played with the keyboard, and saved data survives quit + restart via the `.sav` file (check: `./checks/acceptance-m8.sh`)
- [ ] [ux] After M8: a tester, blind to the author's notes, plays both Tobu Tobu Girl and Renegade Rush in the terminal like a person — starts each game, plays it with the keyboard, quits and restarts — and judges whether each feels like the game it should be (controls discoverable, picture and speed right), reporting what is off (no shell check: the blind play and report are the check)
- [ ] M9 Errors and legacy regressions: an unsupported cartridge type, a missing file and a too-small file each give a one-line error naming the type and exit 1, never a panic; everything the last goal passed still passes — `cpu_instrs` ends `Passed all tests`, `instr_timing` ends `Passed`, Gameboy Doctor `--log` matches, `dmg-acid2` is identical to `reference-dmg.png` (check: `./checks/acceptance-m9.sh`)
- [ ] M10 Docs CI release readiness: CI runs outcomes 1–2 headless (Mooneye zip and Blargg `mem_timing.gb` downloaded in CI from their REFERENCES.md URLs, plus the MBC Mooneye suites), and the version is a minor bump from 0.1.0 printed by `opengb --version` (local proof only — no tag, push or published release required) (check: `./checks/acceptance-m10.sh`)
- [ ] [devops] Release prep: README covers every user-facing feature of GOAL.md, CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code (check: `v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1) && grep -q "^## $v\$" CHANGELOG.md`)
- [ ] M11 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects
