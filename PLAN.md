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


- [x] regression [done-gate]: 1 check(s) fail at the DONE claim: `cargo build --release -p opengb && ./checks/acceptance-m7.sh > /tmp/opencode/m7-dash-diagonal.log 2>&1 && grep -q '^m7: dash-diagonal ok$' /tmp/opencode/m7-dash-diagonal.log && grep -q '^m7: ok$' /tmp/opencode/m7-dash-diagonal.log && ./verify.sh` (part 5 of 6, the other parts are their own items; one cause can be behind several). Start with `.git/openloop-gate-failures-5.md`: it holds the output each one failed with, so do not run them all to see them fail. Work on a few at a time, quickest first, commit after each group, and re-run only those you worked on, as `/home/openloop/.local/bin/openloop gate '<name>'` with the name from that file (never the bare gate: it runs every check and can outlast your session; the loop runs this item's checks together when you finish). First compare each with GOAL.md and the goal changes in TICKETS.md: they win over a check from an earlier goal. One that demands what they have since changed (an old default, count or limit) is outdated: never change the product back for it, retire it (below). Make the others pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md. Retire an outdated one, when GOAL.md or a goal change settles it, by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md, with <old> as named in that file and <new> an active CHECKS.md check of what is asked now (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M7-dash-diagonal Tobu dash in 4 diagonal directions: extend'`)
- [x] regression [done-gate]: 1 check(s) fail at the DONE claim: `cargo build --release -p opengb && ./checks/acceptance-m7.sh > /tmp/opencode/m7-high-score.log 2>&1 && grep -q '^m7: high-score ok$' /tmp/opencode/m7-high-score.log && grep -q '^m7: ok$' /tmp/opencode/m7-high-score.log && ./verify.sh` (part 6 of 6, the other parts are their own items; one cause can be behind several). Start with `.git/openloop-gate-failures-6.md`: it holds the output each one failed with, so do not run them all to see them fail. Work on a few at a time, quickest first, commit after each group, and re-run only those you worked on, as `/home/openloop/.local/bin/openloop gate '<name>'` with the name from that file (never the bare gate: it runs every check and can outlast your session; the loop runs this item's checks together when you finish). First compare each with GOAL.md and the goal changes in TICKETS.md: they win over a check from an earlier goal. One that demands what they have since changed (an old default, count or limit) is outdated: never change the product back for it, retire it (below). Make the others pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md. Retire an outdated one, when GOAL.md or a goal change settles it, by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md, with <old> as named in that file and <new> an active CHECKS.md check of what is asked now (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M7-high-score Tobu high score survives quit and restart: rep'`)
- [x] fix: Speed the debug test leg without touching the loop-protected `verify.sh` (the last attempt failed with "session modified verify.sh, which is not allowed", not on a timeout) — add `[profile.dev] opt-level = 2` to the workspace `Cargo.toml`, so the `cargo test --workspace` that `verify.sh:16` runs and the debug `CARGO_BIN_EXE_opengb` it builds for `tobu_dash`/`tobu_dashdiag` (93.53s/93.22s, still running at 560s) are optimised, with the same workspace tests and same assertions, no test excluded, skipped or split out, and `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` unchanged; do not edit `verify.sh`. (check: `grep -qE '^\[profile\.dev\]' Cargo.toml && grep -qE '^opt-level = 2' Cargo.toml && cargo test --workspace --test tobu_dash --test tobu_dashdiag && ./verify.sh`)
- [x] fix: Guard the `Cargo.toml` speed-up inside `checks/m1.sh` and prove the whole M1 gate finishes inside the loop's 10m0s item limit — add one grep in `checks/m1.sh` (before `cargo build`) asserting `Cargo.toml` still has `[profile.dev]`/`opt-level = 2`, keeping its existing `Cargo.toml`/`gb-core`/`opengb`/`unsafe` greps, the `cargo build --workspace` and `./verify.sh` legs, every test and assertion unchanged, with no time bound added and no test dropped, skipped, split out or weakened to a build-only pass; do not edit `verify.sh`. (check: ./checks/m1.sh)
- [x] [checks] Rework the terminal/graphics done-gate area as a whole — `opengb/tests/kitty_graphics.rs` frame alignment under catch-up pacing together with the CHECKS.md terminal/graphics retirement registry — not by splitting it into a kitty fix and a registry fix, not by restoring `gb-cli`, and not by re-investigating (the diagnosis is recorded in NOTES.md: catch-up pacing steps >1 frame per slow draw, so `frames=150` assumed image==frame and diffed 32448 px, while scanning `Gb` by elapsed wall time gives diff 0; and the gate registry matches only `- [x]` PLAN items, so the `- [!]` M7b-2 retirement could not register in any bold form). The area must end with both behaviours holding together, without weakening any check: (1) `kitty_probe_gets_real_pixel_frames_matching_headless` derives the expected headless frame from the number of frames actually elapsed since spawn (bounded in-process `Gb` scan, as already begun at `opengb/tests/kitty_graphics.rs:380`) and proves the last kitty image pixel-identical (diff 0) to that headless frame deterministically even under CPU load, with `t6_kitty`'s exact title leg, `gfx_alt`, `t2_sizes`, `libbet_title` and `./checks/acceptance-m8.sh` unchanged and green; (2) every terminal/graphics done-gate name in `.git/openloop-gate-failures-1.md` has either exactly one registrable CHECKS.md retirement (bold matching a `- [x]` PLAN item in the gate's form, exactly one active successor such as `kitty-graphics`/`gfx-alt`/`t2-sizes`/`libbet-title`/`m8-renegade-play`, why quoting GOAL.md) or, where the registry cannot match it, no entry at all with its substance pinned by that active successor (as done for M7b-2 via `serial-timing` + the 1916-frame `acceptance-m7.sh` leg). Fix exactly what a single run of the two gate names names, in `opengb/tests/kitty_graphics.rs` and/or CHECKS.md (never change the product back for an outdated check), commit the change with its NOTES.md record, and re-run only those two gate names together. (check: `/home/openloop/.local/bin/openloop gate 'plan [checks] Retire/repoint the terminal/graphics done-gate chec' 'plan M1 Workspace builds clean: cargo workspace with gb-core p'`)