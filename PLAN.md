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
- [x] M8 Renegade Rush playable: title screen matches the reference, a game can be started and played with the keyboard, and saved data survives quit + restart via the `.sav` file (check: `./checks/acceptance-m8.sh`)
- [x] [ux] After M8: a tester, blind to the author's notes, plays both Tobu Tobu Girl and Renegade Rush in the terminal like a person — starts each game, plays it with the keyboard, quits and restarts — and judges whether each feels like the game it should be (controls discoverable, picture and speed right), reporting what is off (no shell check: the blind play and report are the check)
- [x] fix: `p` shows the full `PAUSED` on the status line for Renegade Rush at a 100x40 terminal, as for Tobu (M6: "the status line says `PAUSED`"; the RENEGADERUSH key list overflows 100 columns and the line clips to "PAU"): shorten or wrap the status line so the pause state is readable on every ROM (check: `printf '%s\n' 'wait RENEGADE' 'sleep 2' 'key p' 'sleep 1' 'screen /tmp/opencode/ux-pause.txt' 'key q' 'ended' | /home/openloop/.local/bin/openloop play --size 100x40 -- ./target/release/opengb test-roms/RenegadeRush.gb && grep -q 'PAUSED' /tmp/opencode/ux-pause.txt`)
- [x] [ux] re-check: blind pause probe at 100x40 on Renegade Rush — status line shows the full `PAUSED` after `p` (step that showed it: screen capture 17-rr-pause.txt ended "... p: pause  PAU")
- [x] M9a-0 Diagnose the three `--info` error cases before fixing: run `cargo build --release -p opengb`, create the unsupported (byte `0x147` = `0x08`), too-small (100-byte truncation) and missing fixtures from `roms/dmg-acid2.gb`, and run `--info` on each, recording for each the exit code, number of output lines, first line and whether it panics in `NOTES.md`; inspect the `--info`/ROM-load path in `opengb/src/main.rs` and the `CartridgeError` mapping in `gb-core/src/cartridge.rs` to name which case diverges and why — no source change in this increment (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/m9a-diag && python3 -c "d=bytearray(open('roms/dmg-acid2.gb','rb').read()); d[0x147]=0x08; open('/tmp/opencode/m9a-diag/unsupported.gb','wb').write(d)" && head -c 100 roms/dmg-acid2.gb > /tmp/opencode/m9a-diag/too-small.gb && { echo '== missing =='; ./target/release/opengb --info /tmp/opencode/m9a-diag/missing.gb; echo "missing rc=$?"; echo '== too-small =='; ./target/release/opengb --info /tmp/opencode/m9a-diag/too-small.gb; echo "too-small rc=$?"; echo '== unsupported =='; ./target/release/opengb --info /tmp/opencode/m9a-diag/unsupported.gb; echo "unsupported rc=$?"; } > /tmp/opencode/m9a-diag/output.txt 2>&1; grep -q '^== missing ==$' /tmp/opencode/m9a-diag/output.txt && grep -q '^missing rc=' /tmp/opencode/m9a-diag/output.txt && grep -q '^== too-small ==$' /tmp/opencode/m9a-diag/output.txt && grep -q '^too-small rc=' /tmp/opencode/m9a-diag/output.txt && grep -q '^== unsupported ==$' /tmp/opencode/m9a-diag/output.txt && grep -q '^unsupported rc=' /tmp/opencode/m9a-diag/output.txt`)
- [x] M9a-1 Unsupported cartridge type: `--info` on a `dmg-acid2` copy with byte `0x147` set to `0x08` exits 1 with exactly one non-empty line naming `Unsupported` and no panic; fix the `CartridgeError` mapping in `gb-core/src/cartridge.rs` and/or the `--info` error handling in `opengb/src/main.rs` in this same increment if it diverges (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/m9a-1 && python3 -c "d=bytearray(open('roms/dmg-acid2.gb','rb').read()); d[0x147]=0x08; open('/tmp/opencode/m9a-1/unsupported.gb','wb').write(d)" && if out=$(./target/release/opengb --info /tmp/opencode/m9a-1/unsupported.gb 2>&1); then echo accepted; exit 1; fi && [ "$(printf '%s\n' "$out" | grep -c .)" -eq 1 ] && ! printf '%s' "$out" | grep -qi panic && printf '%s' "$out" | grep -q 'Unsupported'`)
- [x] M9a-2 Too-small file: `--info` on a 100-byte truncation of `dmg-acid2` exits 1 with exactly one non-empty line naming `TooSmall` and no panic; fix the minimum-size / `CartridgeError` mapping in `gb-core/src/cartridge.rs` and/or the `--info` error handling in `opengb/src/main.rs` in this same increment if it diverges (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/m9a-2 && head -c 100 roms/dmg-acid2.gb > /tmp/opencode/m9a-2/too-small.gb && if out=$(./target/release/opengb --info /tmp/opencode/m9a-2/too-small.gb 2>&1); then echo accepted; exit 1; fi && [ "$(printf '%s\n' "$out" | grep -c .)" -eq 1 ] && ! printf '%s' "$out" | grep -qi panic && printf '%s' "$out" | grep -q 'TooSmall'`)
- [ ] M9a-3 Missing file: `--info` on a nonexistent path exits 1 with exactly one non-empty line naming the path (`missing.gb`) and no panic; fix the file-read error handling in `opengb/src/main.rs` in this same increment if it diverges (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/m9a-3 && if out=$(./target/release/opengb --info /tmp/opencode/m9a-3/missing.gb 2>&1); then echo accepted; exit 1; fi && [ "$(printf '%s\n' "$out" | grep -c .)" -eq 1 ] && ! printf '%s' "$out" | grep -qi panic && printf '%s' "$out" | grep -q 'missing.gb'`)
- [ ] M9b Blargg serial regressions: `cpu_instrs` ends `Passed all tests` and `instr_timing` ends `Passed` over `--headless --serial` at the default frame budget; if either fails, fix the CPU/serial path in `gb-core/src/cpu.rs` / `gb-core/src/gb.rs` in this same increment (check: `./checks/fetch-test-roms.sh >/dev/null && cargo build --release -p opengb && out=$(./target/release/opengb --headless --serial test-roms/cpu_instrs/cpu_instrs.gb) && printf '%s\n' "$out" | tail -1 | grep -qx 'Passed all tests' && ! printf '%s\n' "$out" | grep -q 'Failed' && out=$(./target/release/opengb --headless --serial test-roms/instr_timing/instr_timing.gb) && printf '%s\n' "$out" | tail -1 | grep -qx 'Passed' && ! printf '%s\n' "$out" | grep -q 'Failed'`)
- [ ] M9c Gameboy Doctor `--log` regression: the `--log` Observer path in `gb-core/src/gb.rs` (wired by `opengb/src/main.rs`) matches Gameboy Doctor for all 11 individual ROMs, proved by `gb-core/tests/log_doctor.rs` stopping each run at the reference's end rather than dumping a full 4096-frame log per ROM; a real CLI `--log` run still writes the post-boot first line (check: `./checks/fetch-test-roms.sh >/dev/null && cargo test -q -p gb-core --test log_doctor && cargo build --release -p opengb && ./target/release/opengb --headless --frames 60 --log /tmp/opencode/m9c.log roms/dmg-acid2.gb && head -1 /tmp/opencode/m9c.log | grep -qE '^A:01 F:B0 B:00 C:13 D:00 E:D8 H:01 L:4D SP:FFFE PC:0100 PCMEM:00,C3,50,01$'`)
- [ ] fix: `checks/acceptance-m9.sh` `bad()` aborts silently under `set -e` at its first call — the trailing `printf '%s' "$out" | grep -qi panic && { echo ...; exit 1; }` returns 1 when no panic is found (the passing case), so the function returns 1 and `set -e` exits the script before any evidence file is created; all three `--info` legs (M9a-1/2/3) and both serial legs (`cpu_instrs` `Passed all tests`, `instr_timing` `Passed`) pass individually, so this is a harness bug, not an emulator failure. Make the panic guard non-fatal on the pass path (e.g. `if printf '%s' "$out" | grep -qi panic; then echo ...; exit 1; fi`) without weakening any assertion; the top-level `grep && { }` guards in `checks/acceptance-m3.sh`/`checks/acceptance-m5.sh` are safe under `set -e` and need no change (check: `./checks/acceptance-m9.sh`)
- [ ] M9 Legacy regressions complete: `dmg-acid2` at 600 frames is pixel-identical to `test-roms/reference-dmg.png`; with M9a–M9c this completes ACCEPTANCE M9 (errors, both Blargg serial ROMs, Gameboy Doctor `--log`, and the dmg-acid2 picture), fixing any PPU regression in `gb-core/src/ppu.rs` in this same increment if the picture diverges (check: `./checks/acceptance-m9.sh`)
- [ ] M10 Docs CI release readiness: CI runs outcomes 1–2 headless (Mooneye zip and Blargg `mem_timing.gb` downloaded in CI from their REFERENCES.md URLs, plus the MBC Mooneye suites), and the version is a minor bump from 0.1.0 printed by `opengb --version` (local proof only — no tag, push or published release required) (check: `./checks/acceptance-m10.sh`)
- [ ] [devops] Release prep: README covers every user-facing feature of GOAL.md, CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code (check: `v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1) && grep -q "^## $v\$" CHANGELOG.md`)
- [ ] M11 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects
