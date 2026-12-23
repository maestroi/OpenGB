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
- [x] fix: `checks/acceptance-m9.sh` `bad()` aborts silently under `set -e` at its first call — the trailing `printf '%s' "$out" | grep -qi panic && { echo ...; exit 1; }` returns 1 when no panic is found (the passing case), so the function returns 1 and `set -e` exits the script before any evidence file is created; all three `--info` legs (M9a-1/2/3) and both serial legs (`cpu_instrs` `Passed all tests`, `instr_timing` `Passed`) pass individually, so this is a harness bug, not an emulator failure. Make the panic guard non-fatal on the pass path (e.g. `if printf '%s' "$out" | grep -qi panic; then echo ...; exit 1; fi`) without weakening any assertion; the top-level `grep && { }` guards in `checks/acceptance-m3.sh`/`checks/acceptance-m5.sh` are safe under `set -e` and need no change (check: `./checks/acceptance-m9.sh`)
- [x] M9 Legacy regressions complete: `dmg-acid2` at 600 frames is pixel-identical to `test-roms/reference-dmg.png`; with M9a–M9c this completes ACCEPTANCE M9 (errors, both Blargg serial ROMs, Gameboy Doctor `--log`, and the dmg-acid2 picture), fixing any PPU regression in `gb-core/src/ppu.rs` in this same increment if the picture diverges (check: `./checks/acceptance-m9.sh`)
- [x] M10 Docs CI release readiness: CI runs outcomes 1–2 headless (Mooneye zip and Blargg `mem_timing.gb` downloaded in CI from their REFERENCES.md URLs, plus the MBC Mooneye suites), and the version is a minor bump from 0.1.0 printed by `opengb --version` (local proof only — no tag, push or published release required) (check: `./checks/acceptance-m10.sh`)
- [x] (T7) CI runs once per update: in `.github/workflows/ci.yml` change the bare `push:` trigger to `push: branches: [main]` and keep the `pull_request:` trigger, keeping every step CI has today (the release workflow stays as it is) (check: `python3 -c "import yaml; d=yaml.safe_load(open('.github/workflows/ci.yml')); on=d.get(True) or d.get('on'); assert on['push']['branches']==['main'], on; assert 'pull_request' in on, on; runs=chr(10).join(s.get('run','') for s in d['jobs']['verify']['steps']); assert len(d['jobs']['verify']['steps'])>=12; assert all(x in runs for x in ['fetch-test-roms','verify.sh','acceptance-m2.sh','acceptance-m4.sh','fetch-mooneye','run-mooneye','cpu_instrs','instr_timing','reference-dmg'])"`)
- [x] [devops] Release prep: README covers every user-facing feature of GOAL.md, CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code — TRY-IT.md still says `gb-cli`/`0.1.0` throughout (the old version-only check passed anyway, so it is strengthened here to prove the docs, not just the version heading) (check: `v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1) && grep -q "^## $v\$" CHANGELOG.md && ! grep -q 'gb-cli' README.md TRY-IT.md ARCHITECTURE.md && grep -q "opengb $v" TRY-IT.md && grep -qi 'MBC5' README.md`)
- [x] fix: Tobu input timing — premise of the original item was false (wiki: Tobu Tobu Girl): the game's `enterLogos` never polls the joypad and its first poll is `enterIntro`'s `CLICKED(J_START)` at frame 709 of this build, so a press released at frame 700 cannot register on a correct emulator; lead re-verified fresh 2026-12-23 that holding Start 400–750 differs by 20459 px and pressing 1600–1700 on the drawn title differs by 13569 px from no-input. No emulator change is expected — this pins that input takes effect as soon as the game polls (intro/title), using a scratch ROM copy so no `.sav` lands in `roms/` (check: `cargo build --release -p opengb && mkdir -p /tmp/opencode/fx-tobu && cp roms/tobu.gb /tmp/opencode/fx-tobu/tobu.gb && printf '400 0x0008\n750 0x0000\n' > /tmp/opencode/fx-tobu/intro.txt && printf '1600 0x0008\n1700 0x0000\n' > /tmp/opencode/fx-tobu/title.txt && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 1000 --input /tmp/opencode/fx-tobu/intro.txt --screenshot /tmp/opencode/fx-tobu/intro.png /tmp/opencode/fx-tobu/tobu.gb && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 1000 --screenshot /tmp/opencode/fx-tobu/noinput1000.png /tmp/opencode/fx-tobu/tobu.gb && ! cmp -s /tmp/opencode/fx-tobu/intro.png /tmp/opencode/fx-tobu/noinput1000.png && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 2000 --input /tmp/opencode/fx-tobu/title.txt --screenshot /tmp/opencode/fx-tobu/title.png /tmp/opencode/fx-tobu/tobu.gb && rm -f /tmp/opencode/fx-tobu/tobu.sav && ./target/release/opengb --headless --frames 2000 --screenshot /tmp/opencode/fx-tobu/noinput2000.png /tmp/opencode/fx-tobu/tobu.gb && ! cmp -s /tmp/opencode/fx-tobu/title.png /tmp/opencode/fx-tobu/noinput2000.png`)
- [ ] regression [ci]: GitHub CI fails on the pushed branch: workflow "CI" failure (https://github.com/maestroi/QwenGB/actions/runs/51193697312), on the pull request: the branch merged with the default branch, so merge origin's default branch in to reproduce: failed job "verify" step "Run ./verify.sh"; workflow "CI" failure (https://github.com/maestroi/QwenGB/actions/runs/51193686364): failed job "verify" step "Run ./verify.sh". The failed steps' log is in .git/openloop-ci-failed.log (if present): read it first. Read the workflow file, then reproduce the failing step locally the way the runner runs it (a fresh clone in a temp dir, no terminal: stdin from /dev/null, `setsid`, no TERM; only the tools the workflow installs) and fix the cause in the code or tests; never weaken or skip the check in the workflow. (check: `/home/openloop/.local/bin/openloop ci`)
- [ ] fix: Renegade Rush's title screen never reacts to any button in the terminal frontend — fresh blind tester 2026-12-23: `openloop play` tmux 100x40 on test-roms/RenegadeRush.gb, Enter/X/Z/Space/Backspace/arrows pressed from t+3 s to t+20 s, with the existing .sav and with a fresh copy without one: every captured screen byte-identical to the title (cmp; evidence screens 18-32), while headless on the same ROM with `--input` holding Start frames 400-900 differs by 3697 px (checks/png.py cmp), so the core takes RR input and the terminal path does not deliver it — a first-time player cannot start RR (GOAL outcome 4, ACCEPTANCE M8, PLAN-archive M8a/M8b [x]); make RR startable and keyboard-playable in the terminal frontend as it already is headless (check: `rm -f /tmp/opencode/rr-fix-a.txt /tmp/opencode/rr-fix-b.txt && (printf '%s\n' 'wait 10s RUSH' 'sleep 12' 'screen /tmp/opencode/rr-fix-a.txt' 'key x' 'sleep 2' 'key Return' 'sleep 2' 'screen /tmp/opencode/rr-fix-b.txt' 'key Escape' 'ended 6s 0' | timeout 120 /home/openloop/.local/bin/openloop play --size 100x40 -- ./target/release/opengb test-roms/RenegadeRush.gb) && ! cmp -s /tmp/opencode/rr-fix-a.txt /tmp/opencode/rr-fix-b.txt`)
- [ ] M11 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects
