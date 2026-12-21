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

- [x] [checks] Build a check for each ACCEPTANCE milestone: `checks/acceptance-m1.sh` … `checks/acceptance-m10.sh`, one small script per milestone (M1 renamed terminal play / dmg-acid2 identical, M2 MBC1+MBC5 Mooneye, M3 MBC3, M4 mem_timing + Mooneye timing, M5 battery `.sav`, M6 pause/speed, M7 Tobu, M8 Renegade Rush, M9 errors + legacy regressions, M10 CI/version local proof), each exiting 0 exactly when its milestone is met, fetching its own ROMs from REFERENCES.md URLs, and none testing PLAN.md or the loop's own files (check: `for i in 1 2 3 4 5 6 7 8 9 10; do test -x "checks/acceptance-m$i.sh" && sh -n "checks/acceptance-m$i.sh" || exit 1; done && ! grep -q 'PLAN\.md' checks/acceptance-m*.sh`)
- [x] M1a Walking skeleton, headless: rename `gb-cli` to `opengb` (crate, binary, `--version`/`--help`/error messages) and re-prove the thinnest end-to-end path — `cartridge → cpu/mmu/ppu → gb → main` — by running a real ROM headless to a 160×144 screenshot (check: `cargo build --release -p opengb && ./target/release/opengb --version | grep -q '^opengb ' && ./target/release/opengb --headless --frames 3 --screenshot /tmp/opencode/m1a.png roms/dmg-acid2.gb && python3 -c "from PIL import Image; assert Image.open('/tmp/opencode/m1a.png').size == (160, 144)"`)
- [x] M1b Terminal rung: `opengb ROM` draws the picture in the terminal (real-pixel protocols where the terminal speaks them, half-block fallback), status line with title and keys, arrows/X/Z/Enter/Backspace key map, `Esc`/`q` quits restoring the terminal (check: `cargo build --release -p opengb && printf 'wait LIBBET\nsleep 2\nscreen /tmp/opencode/m1b.txt\nkey q\nended\n' | openloop play --size 160x80 -- ./target/release/opengb roms/libbet.gb && grep -q LIBBET /tmp/opencode/m1b.txt`)
- [x] M1 Renamed terminal play (MVP): `opengb` draws 160×144 via kitty/iTerm/sixel real pixels at whole-number scale fitting the window, else half-block fallback; key map and `Esc`/`q` quit as in M1b; `--info`, `--headless --frames N --screenshot`, `--serial` and `--log` unchanged; headless `dmg-acid2` at 600 frames is identical to `reference-dmg.png` (check: `./checks/acceptance-m1.sh`)
- [ ] [ux] After M1 (MVP): a tester, blind to the author's notes, plays `roms/libbet.gb` and `roms/dmg-acid2.gb` in the terminal like a person — starts a game with the keys on the status line, moves, quits with `Esc`/`q` and checks the shell is restored — and judges whether the picture, speed and keys feel like a terminal Game Boy emulator they would expect, reporting what is off (no shell check: the blind play and report are the check)
- [ ] fix: [ux] dmg-acid2 runs past its first scene — the ROM is frozen on its opening picture (terminal screens byte-identical for 18 s across two runs; headless frames 300/1800/3600 identical and equal to reference-dmg.png), so the second test ROM cannot be played; make its PPU effects animate in the terminal as on hardware (check: `printf 'sleep 3\nscreen /tmp/opencode/fx-a.txt\nsleep 12\nscreen /tmp/opencode/fx-b.txt\nkey q\nended\n' | openloop play --size 100x40 -- ./target/release/opengb roms/dmg-acid2.gb && ! cmp -s /tmp/opencode/fx-a.txt /tmp/opencode/fx-b.txt`)
- [ ] [ux] re-check: the acid2 fix above — steps that showed it: 10/11/12-acid2-t{1,2,3}.txt and 13/14/18/19-acid2-*.txt byte-identical across two openloop play runs, headless --frames 300/1800/3600 identical; re-run the fix check and expect the two screens to differ
- [ ] [devops] CI and release pipeline for `opengb`: CI runs the repo gate plus this goal's headless outcomes, the release workflow publishes the `opengb` binary to GitHub Releases on a `v*` tag (tag must match the manifest version), versioning stays single-sourced in the root `Cargo.toml` — proved locally only, no tag/push/publish required (check: `python3 -c "import yaml, glob; [yaml.safe_load(open(f)) for f in sorted(glob.glob('.github/workflows/*.yml'))]" && grep -qE 'v\*|tags' .github/workflows/release.yml && grep -q 'opengb' .github/workflows/release.yml && grep -q 'opengb' .github/workflows/ci.yml && rm -rf /tmp/opencode/fresh && git clone -q . /tmp/opencode/fresh && cargo build --manifest-path /tmp/opencode/fresh/Cargo.toml -p opengb && /tmp/opencode/fresh/target/debug/opengb --version | grep -q "$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1)"`)
- [ ] M2a MBC5 names: `--info` prints `MBC5`, `MBC5+RAM`, `MBC5+RAM+BATTERY` etc. by name for types `$19`/`$1A`/`$1B`/`$1E` (check: `cargo test -q -p opengb --test info_mbc5`)
- [ ] M2b MBC5 banking, simplest ground truth first: 9-bit ROM bank in two parts (`$2000–$2FFF` low, `$3000–$3FFF` bit 8), bank 0 allowed at `$4000–$7FFF`, RAM enable `$0A` at `$0000–$1FFF`, RAM bank `$00–$0F` at `$4000–$5FFF`; add `checks/fetch-mooneye.sh` (sha1-verified Mooneye zip into git-ignored `test-roms/mooneye/`) and `checks/run-mooneye.sh`, and get one `emulator-only/mbc5/` ROM passing headless (check: `cargo build --release -p opengb && ./checks/fetch-mooneye.sh && ./checks/run-mooneye.sh "$(ls test-roms/mooneye/emulator-only/mbc5/*.gb | head -n 1)"`)
- [ ] M2 MBC1 and MBC5 banking: every `emulator-only/mbc1/` ROM except `multicart_rom_8Mb` and every `emulator-only/mbc5/` ROM passes headless `--serial` as bytes 3, 5, 8, 13, 21, 34, and `--info` names the MBC5 types (check: `./checks/acceptance-m2.sh`)
- [ ] M3a MBC3 names and boot: `--info` prints the MBC3 battery names for types `$0F`/`$10`/`$13`, and a headless run of an MBC3 ROM exits without panic (check: `cargo test -q -p opengb --test info_mbc3`)
- [ ] M3b MBC3 banking without clock: 7-bit ROM bank at `$2000–$3FFF` (writing 0 selects 1), RAM enable at `$0000–$1FFF`, `$4000–$5FFF` picks RAM bank `$00–$07` or clock register `$08–$0C` at `$A000–$BFFF`, `$00` then `$01` to `$6000–$7FFF` latches the clock; clock registers only hold what was written and never tick (check: `cargo test -q -p gb-core --test mbc3`)
- [ ] M3 MBC3 banking without clock: ROM banks and battery RAM work, `--info` names the MBC3 battery types, and a headless run of an MBC3 ROM completes without panic (check: `./checks/acceptance-m3.sh`)
- [ ] M4a Timer timing: all Mooneye `acceptance/timer/` tests pass headless — DIV, TIMA, TMA, TAC and the obscure behaviour (DIV writes, TAC changes, TIMA reload delay) (check: `./checks/run-mooneye.sh test-roms/mooneye/acceptance/timer/*.gb`)
- [ ] M4b DMA and interrupt timing: Mooneye `acceptance/oam_dma/basic`, `reg_read`, `sources-GS` (160 M-cycle `$FF46` copy) and `acceptance/interrupts/ie_push`, `if_ie_registers`, `intr_timing`, `ei_sequence`, `ei_timing`, `di_timing-GS`, `halt_ime0_ei`, `halt_ime1_timing`, `rapid_di_ei`, `div_timing`, `boot_regs-dmgABC` pass headless (check: `./checks/run-mooneye.sh $(find test-roms/mooneye -type f \( -name 'basic.gb' -o -name 'reg_read.gb' -o -name 'sources-GS.gb' -o -name 'ie_push.gb' -o -name 'if_ie_registers.gb' -o -name 'intr_timing.gb' -o -name 'ei_sequence.gb' -o -name 'ei_timing.gb' -o -name 'di_timing-GS.gb' -o -name 'halt_ime0_ei.gb' -o -name 'halt_ime1_timing.gb' -o -name 'rapid_di_ei.gb' -o -name 'div_timing.gb' -o -name 'boot_regs-dmgABC.gb' \) | sort)`)
- [ ] M4 Timer DMA interrupts timing: Blargg's `mem_timing.gb` reports that all its tests passed over `--serial` (exact final text recorded from a real run), on top of the M4a/M4b Mooneye timing passes (check: `./checks/acceptance-m4.sh`)
- [ ] M5 Battery saves survive restart: for types ending `+BATTERY`, on quit (and at end of `--headless`) raw cartridge RAM (`$A000–$BFFF`) is written byte-for-byte to `<ROM name>.sav` beside the ROM, size from header `$0149` (`$02`=8 KB, `$03`=32 KB, `$04`=128 KB, `$05`=64 KB); a missing `.sav` is a fresh cartridge and a wrong-size `.sav` gives a one-line warning and a fresh cartridge, never a panic; `.sav` files are git-ignored (check: `./checks/acceptance-m5.sh`)
- [ ] M6a Pause: `p` pauses and resumes; while paused the status line says `PAUSED` and the picture stays on screen; the status line lists every key, including `p` (check: `cargo build --release -p opengb && printf 'wait LIBBET\nsleep 2\nscreen /tmp/opencode/m6a.before.txt\nkey p\nsleep 1\nscreen /tmp/opencode/m6a.paused.txt\nkey p\nsleep 1\nscreen /tmp/opencode/m6a.resumed.txt\nkey q\nended\n' | openloop play --size 160x80 -- ./target/release/opengb roms/libbet.gb && grep -q PAUSED /tmp/opencode/m6a.paused.txt && sed -n '73p' /tmp/opencode/m6a.before.txt | grep -qi pause && head -72 /tmp/opencode/m6a.before.txt > /tmp/opencode/m6a.before.pic && head -72 /tmp/opencode/m6a.paused.txt > /tmp/opencode/m6a.paused.pic && cmp -s /tmp/opencode/m6a.before.pic /tmp/opencode/m6a.paused.pic`)
- [ ] M6 Pause and steady speed: `p` pauses/resumes with the status line showing `PAUSED` and the picture held (M6a), and the game runs at the Game Boy's own speed (~59.7 frames a second) without drifting — one minute of play is one minute of game time, dropping drawn frames when the terminal is slow, never slowing the game (check: `cargo test -q -p opengb --test pacing`)
- [ ] [ux] After M6: a tester, blind to the author's notes, plays `roms/libbet.gb` in the terminal like a person — pauses with `p` and resumes, checks the status line names every key, quits and restarts, and judges whether the speed feels steady and the pause behaves like a person expects from this kind of product, reporting what is off (no shell check: the blind play and report are the check)
- [ ] M7a Tobu Tobu Girl fetched: commit `roms/tobu.gb` (sha1-verified, Tangram Games credit in `roms/LICENSES.md`); `--info` prints `TOBU`, `MBC1+RAM+BATTERY`, 256 KB (check: `printf '%s  %s\n' '8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150' roms/tobu.gb | sha1sum -c - && cargo build --release -p opengb && ./target/release/opengb --info roms/tobu.gb | grep -q 'title: TOBU' && ./target/release/opengb --info roms/tobu.gb | grep -q 'type: MBC1+RAM+BATTERY' && ./target/release/opengb --info roms/tobu.gb | grep -q 'rom: 256 KiB'`)
- [ ] M7b Tobu title screen: headless screenshot matches `screenshot1.bmp` from REFERENCES.md (check: `curl -fsSL -o /tmp/opencode/tobu-ref.bmp https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/screenshot1.bmp && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/tobu.png roms/tobu.gb && python3 -c "from PIL import Image; Image.open('/tmp/opencode/tobu-ref.bmp').convert('RGB').save('/tmp/opencode/tobu-ref.png')" && python3 checks/png.py cmp /tmp/opencode/tobu.png /tmp/opencode/tobu-ref.png`)
- [ ] M7 Tobu Tobu Girl playable: title and play screens match the reference, Left/Right move and the dash button plus a direction dashes in 8 directions, and a high score set in one run is still shown after quitting and starting it again via the `.sav` file (check: `./checks/acceptance-m7.sh`)
- [ ] [ux] After M7: a tester, blind to the author's notes, plays Tobu Tobu Girl in the terminal like a person — reaches the title, starts a level, moves and dashes, quits and restarts to see whether a saved high score survived — and judges whether it feels like the arcade platformer it should be, reporting what is off (no shell check: the blind play and report are the check)
- [ ] M8a Renegade Rush fetched: download `RenegadeRush.gb` sha1-verified into git-ignored `test-roms/` (never committed); `--info` prints `RENEGADERUSH`, `MBC5+RAM+BATTERY`, 64 KB (check: `printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - && cargo build --release -p opengb && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'title: RENEGADERUSH' && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'type: MBC5+RAM+BATTERY' && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'rom: 64 KiB'`)
- [ ] M8b Renegade Rush title screen: headless screenshot matches `screenshots/title.png` from REFERENCES.md (check: `curl -fsSL -o /tmp/opencode/renegade-title.png https://raw.githubusercontent.com/QuinnPainter/Renegade-Rush/main/screenshots/title.png && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/renegade.png test-roms/RenegadeRush.gb && python3 checks/png.py cmp /tmp/opencode/renegade.png /tmp/opencode/renegade-title.png`)
- [ ] M8 Renegade Rush playable: title screen matches the reference, a game can be started and played with the keyboard, and saved data survives quit + restart via the `.sav` file (check: `./checks/acceptance-m8.sh`)
- [ ] [ux] After M8: a tester, blind to the author's notes, plays both Tobu Tobu Girl and Renegade Rush in the terminal like a person — starts each game, plays it with the keyboard, quits and restarts — and judges whether each feels like the game it should be (controls discoverable, picture and speed right), reporting what is off (no shell check: the blind play and report are the check)
- [ ] M9 Errors and legacy regressions: an unsupported cartridge type, a missing file and a too-small file each give a one-line error naming the type and exit 1, never a panic; everything the last goal passed still passes — `cpu_instrs` ends `Passed all tests`, `instr_timing` ends `Passed`, Gameboy Doctor `--log` matches, `dmg-acid2` is identical to `reference-dmg.png` (check: `./checks/acceptance-m9.sh`)
- [ ] M10 Docs CI release readiness: CI runs outcomes 1–2 headless (Mooneye zip and Blargg `mem_timing.gb` downloaded in CI from their REFERENCES.md URLs, plus the MBC Mooneye suites), and the version is a minor bump from 0.1.0 printed by `opengb --version` (local proof only — no tag, push or published release required) (check: `./checks/acceptance-m10.sh`)
- [ ] [devops] Release prep: README covers every user-facing feature of GOAL.md, CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code (check: `v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1) && grep -q "^## $v\$" CHANGELOG.md`)
- [ ] M11 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects
