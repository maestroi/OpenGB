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
- [x] fix: Tobu high score is shown after restart on the game's high-score screen, not the title (GOAL §3: "a high score set in one run is still shown after quitting and starting it again" — the game only draws it there): the title never reads the score table (`initTitle`/`enterTitle` in `title.c` touch no `ram_data`; only `_highscoreUpdateScreen` in `highscore.c` draws it, from select-menu selection 6, wiki: Tobu Tobu Girl), so a 1916-frame title diff is impossible on a correct build (measured `identical` saved vs fresh, 3×) and must not be chased; commit `checks/tobu-highscore-screen.input` (Start `0x08` at 1912, four 10-frame Right `0x10` pulses 200 frames apart, Start `0x08` at 2900, reaching the high-score screen) and pin it: a scored `.sav` (6200-frame `checks/tobu-highscore.input` run) vs a fresh run at 3200 frames must differ (measured 201 px, y 89–94, first score row); if it does not, fix the `.sav` load / `--input` handling in `opengb/src/battery.rs` / `opengb/src/main.rs` in this same increment — do not draw a score overlay on the title (breaks the pixel-identical `screenshot1.bmp` leg) and do not re-record a golden (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/ux-hs && cp roms/tobu.gb /tmp/opencode/ux-hs/fresh.gb && rm -f /tmp/opencode/ux-hs/fresh.sav && ./target/release/opengb --headless --frames 3200 --input checks/tobu-highscore-screen.input --screenshot /tmp/opencode/ux-hs/fresh.png /tmp/opencode/ux-hs/fresh.gb && cp roms/tobu.gb /tmp/opencode/ux-hs/saved.gb && rm -f /tmp/opencode/ux-hs/saved.sav && ./target/release/opengb --headless --frames 6200 --input checks/tobu-highscore.input /tmp/opencode/ux-hs/saved.gb && ./target/release/opengb --headless --frames 3200 --input checks/tobu-highscore-screen.input --screenshot /tmp/opencode/ux-hs/saved.png /tmp/opencode/ux-hs/saved.gb && ! python3 checks/png.py cmp /tmp/opencode/ux-hs/saved.png /tmp/opencode/ux-hs/fresh.png | grep -q '^identical'`)
- [x] [ux] re-check: blind restart with a scored .sav (checks/tobu-highscore.input run): navigate the select menu to selection 6 and press Start to reach the high-score screen, and judge whether the stored score is shown there versus a fresh .sav (blank first row) — not the title, which never draws the score (wiki: Tobu Tobu Girl)
- [x] M8a Renegade Rush fetched: download `RenegadeRush.gb` sha1-verified into git-ignored `test-roms/` (never committed); `--info` prints `RENEGADERUSH`, `MBC5+RAM+BATTERY`, 64 KB (check: `printf '%s  %s\n' '16a3534909c8c932896ebd12a6745d334a6b3278' test-roms/RenegadeRush.gb | sha1sum -c - && cargo build --release -p opengb && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'title: RENEGADERUSH' && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'type: MBC5+RAM+BATTERY' && ./target/release/opengb --info test-roms/RenegadeRush.gb | grep -q 'rom: 64 KiB'`)
- [x] M8b Renegade Rush title screen: headless screenshot matches `screenshots/title.png` from REFERENCES.md (check: `curl -fsSL -o /tmp/opencode/renegade-title.png https://raw.githubusercontent.com/QuinnPainter/Renegade-Rush/main/screenshots/title.png && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/renegade.png test-roms/RenegadeRush.gb && python3 checks/png.py down2 /tmp/opencode/renegade-title.png /tmp/opencode/renegade-title-160.png && python3 checks/png.py cmp /tmp/opencode/renegade.png /tmp/opencode/renegade-title-160.png | grep -q '^identical'`)
- [x] M8 Renegade Rush playable: title screen matches the reference, a game can be started and played with the keyboard, and saved data survives quit + restart via the `.sav` file (check: `./checks/acceptance-m8.sh`)
- [x] [ux] After M8: a tester, blind to the author's notes, plays both Tobu Tobu Girl and Renegade Rush in the terminal like a person — starts each game, plays it with the keyboard, quits and restarts — and judges whether each feels like the game it should be (controls discoverable, picture and speed right), reporting what is off (no shell check: the blind play and report are the check)
- [x] fix: `p` shows the full `PAUSED` on the status line for Renegade Rush at a 100x40 terminal, as for Tobu (M6: "the status line says `PAUSED`"; the RENEGADERUSH key list overflows 100 columns and the line clips to "PAU"): shorten or wrap the status line so the pause state is readable on every ROM (check: `printf '%s\n' 'wait RENEGADE' 'sleep 2' 'key p' 'sleep 1' 'screen /tmp/opencode/ux-pause.txt' 'key q' 'ended' | /home/openloop/.local/bin/openloop play --size 100x40 -- ./target/release/opengb test-roms/RenegadeRush.gb && grep -q 'PAUSED' /tmp/opencode/ux-pause.txt`)
- [x] [ux] re-check: blind pause probe at 100x40 on Renegade Rush — status line shows the full `PAUSED` after `p` (step that showed it: screen capture 17-rr-pause.txt ended "... p: pause  PAU")
- [ ] M9a Errors: an unsupported cartridge type, a missing file and a too-small file each give a one-line error naming the problem (unsupported names `Unsupported`, too-small names `TooSmall`, missing names the path) and exit 1, never a panic — fix the error handling in `opengb/src/main.rs` and the `CartridgeError` mapping in `gb-core/src/cartridge.rs` in this same increment if any case diverges (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/m9a && python3 -c "d=bytearray(open('roms/dmg-acid2.gb','rb').read()); d[0x147]=0x08; open('/tmp/opencode/m9a/unsupported.gb','wb').write(d)" && head -c 100 roms/dmg-acid2.gb > /tmp/opencode/m9a/too-small.gb && for f in /tmp/opencode/m9a/missing.gb /tmp/opencode/m9a/too-small.gb /tmp/opencode/m9a/unsupported.gb; do if out=$(./target/release/opengb --info "$f" 2>&1); then echo "accepted $f"; exit 1; fi; [ "$(printf '%s\n' "$out" | grep -c .)" -eq 1 ] || exit 1; printf '%s' "$out" | grep -qi panic && exit 1; done && ./target/release/opengb --info /tmp/opencode/m9a/unsupported.gb 2>&1 | grep -q 'Unsupported' && ./target/release/opengb --info /tmp/opencode/m9a/too-small.gb 2>&1 | grep -q 'TooSmall' && ./target/release/opengb --info /tmp/opencode/m9a/missing.gb 2>&1 | grep -q 'missing.gb'`)
- [ ] M9b Blargg serial regressions: `cpu_instrs` ends `Passed all tests` and `instr_timing` ends `Passed` over `--headless --serial` at the default frame budget; if either fails, fix the CPU/serial path in `gb-core/src/cpu.rs` / `gb-core/src/gb.rs` in this same increment (check: `./checks/fetch-test-roms.sh >/dev/null && cargo build --release -p opengb && out=$(./target/release/opengb --headless --serial test-roms/cpu_instrs/cpu_instrs.gb) && printf '%s\n' "$out" | tail -1 | grep -qx 'Passed all tests' && ! printf '%s\n' "$out" | grep -q 'Failed' && out=$(./target/release/opengb --headless --serial test-roms/instr_timing/instr_timing.gb) && printf '%s\n' "$out" | tail -1 | grep -qx 'Passed' && ! printf '%s\n' "$out" | grep -q 'Failed'`)
- [ ] M9c Gameboy Doctor `--log` regression: the `--log` Observer path in `gb-core/src/gb.rs` (wired by `opengb/src/main.rs`) matches Gameboy Doctor for all 11 individual ROMs, proved by `gb-core/tests/log_doctor.rs` stopping each run at the reference's end rather than dumping a full 4096-frame log per ROM; a real CLI `--log` run still writes the post-boot first line (check: `./checks/fetch-test-roms.sh >/dev/null && cargo test -q -p gb-core --test log_doctor && cargo build --release -p opengb && ./target/release/opengb --headless --frames 60 --log /tmp/opencode/m9c.log roms/dmg-acid2.gb && head -1 /tmp/opencode/m9c.log | grep -qE '^A:01 F:B0 B:00 C:13 D:00 E:D8 H:01 L:4D SP:FFFE PC:0100 PCMEM:00,C3,50,01$'`)
- [ ] M9 Legacy regressions complete: `dmg-acid2` at 600 frames is pixel-identical to `test-roms/reference-dmg.png`; with M9a–M9c this completes ACCEPTANCE M9 (errors, both Blargg serial ROMs, Gameboy Doctor `--log`, and the dmg-acid2 picture), fixing any PPU regression in `gb-core/src/ppu.rs` in this same increment if the picture diverges (check: `./checks/acceptance-m9.sh`)
- [ ] M10 Docs CI release readiness: CI runs outcomes 1–2 headless (Mooneye zip and Blargg `mem_timing.gb` downloaded in CI from their REFERENCES.md URLs, plus the MBC Mooneye suites), and the version is a minor bump from 0.1.0 printed by `opengb --version` (local proof only — no tag, push or published release required) (check: `./checks/acceptance-m10.sh`)
- [ ] [devops] Release prep: README covers every user-facing feature of GOAL.md, CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code (check: `v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1) && grep -q "^## $v\$" CHANGELOG.md`)
- [ ] M11 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects
