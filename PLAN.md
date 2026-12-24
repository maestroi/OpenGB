# PLAN.md — OpenGB goal 3: save states, Game Boy Color, game list

Shape: walking skeleton (`M1a`) → MVP (ACCEPTANCE **M1**) → deepen one ACCEPTANCE
milestone at a time (M2–M9) → release prep → final `M10 [ux]` release play.
Labels are the ACCEPTANCE.md milestone an item delivers, never plan order. A
session works on an item until its `(check: ...)` passes; items may take several
sessions. Each item's check tests only what that item adds — the DONE gate
re-runs every check at the end.

Rulings (recorded here):

- **Local-proof ruling.** No check may require a tag, a push, a merge or a
  published release (a person does those after this goal). GOAL.md's "Done
  means" `v*` tag and ACCEPTANCE M9's tag wording are delivered locally: M9
  bumps the version and leaves `release.yml` ready; a person pushes the tag.
  The CHECKS.md entry `version-bump` pins `opengb 0.2.0`; M9 updates the
  `version_bump` test's expected version to the new manifest version in the
  same increment, so that old pin stays green instead of being retired.
- **Check-script naming.** `checks/acceptance-m*.sh` and `checks/m*.sh` belong
  to the previous goal's milestones (see CHECKS.md) and are not reused or
  re-run by this plan. This goal's one script per ACCEPTANCE milestone is
  `checks/g3-m1.sh` … `checks/g3-m9.sh` (goal 3; goals/ holds 01 and 02).
- **Fix items.** `- [ ] fix: ...` items are added only for one failing or weak
  check after a milestone closed; none are planned up front.
- **[ux] items** are played by a fresh tester blind to the author's notes; the
  play is the check, so they carry no `(check: ...)` command.
- **Harness merged into the milestones.** The separate nine-script "Check
  harness" item is deleted: nine acceptance scripts in one item is a
  subsystem-sized milestone, and its red-first premise is false for
  `g3-m1.sh` (M1a already landed the split==whole mechanism, CHECKS
  `save-state`). Each milestone item lands its own `checks/g3-mN.sh` as its
  check, red-first while its feature is absent.
- **Item checks test only what the item adds.** M1's script proves the
  libbet + RenegadeRush equalities and the `--log` equality for all three
  (tobu's PNG/`--dump-state`/`.sav` equality stays pinned by the `save-state`
  CHECKS bullet, not re-run); M4's script proves the colour legs only —
  earlier goals' ROM regressions stay in their own CHECKS bullets and the
  DONE gate, not re-run inside `g3-m4.sh`.
- **Release-prep check strengthened.** Its old single grep (`## <manifest
  version>` in CHANGELOG.md) passes trivially today (## 0.2.0 exists) and
  after M9; it now also requires README to document `--save-state`,
  `--load-state`, F5, F9, `.sav`, colour and the game list (GOAL "Done
  means": README explains save states, what they do to the `.sav`, colour
  games, the game list).
- **CI regression item deleted (this run).** The disputed item's premise is
  false: the PR's red CI is account billing ("The job was not started because
  recent account payments have failed or your spending limit needs to be
  increased", runs 51580220901 / 51582913506 / 51583168488; wiki/CI Billing
  Failure.md) — only a person can fix it, the same category as the local-proof
  ruling's tag/push/merge; no code defect is evidenced (the new `g3-m1.sh` step
  and `./verify.sh` both pass on a fresh clone of the merged tree, headless).
  Every local rewrite would only re-run checks that already exist ([devops]'s
  fresh-clone workflow proof, the `g3-m1` CHECKS bullet, M9's CI-legs proof),
  so the item is deleted as a duplicate of M9's local CI proof — GOAL.md's
  "CI also runs outcomes 1, 3, 4 and 7 headless" stays with M9 — and it no
  longer holds M2 behind a human-only fix.

- [x] M1a Walking skeleton — headless `--save-state FILE` / `--load-state FILE` exist: a 300-frame run saves a state, a second run loads it and continues to a screenshot the user sees; the thin path runs cartridge → gb-core state capture/restore → battery (`.sav` at end of run) → main → PNG; term/graphics already run end-to-end from goal 2 and carry M2's F5 and M4's colour: (check: `cargo build -q -p opengb && mkdir -p /tmp/opencode/g3 && cp roms/tobu.gb /tmp/opencode/g3/tobu.gb && rm -f /tmp/opencode/g3/s.state /tmp/opencode/g3/*.sav /tmp/opencode/g3/*.png && ./target/debug/opengb --headless --frames 300 --save-state /tmp/opencode/g3/s.state /tmp/opencode/g3/tobu.gb && ./target/debug/opengb --headless --frames 300 --load-state /tmp/opencode/g3/s.state --screenshot /tmp/opencode/g3/split.png /tmp/opencode/g3/tobu.gb && test -s /tmp/opencode/g3/s.state && test -s /tmp/opencode/g3/split.png`)
- [x] [devops] CI + release pipeline near the start: `ci.yml` builds the workspace from a fresh clone and runs `verify.sh`; `release.yml` builds the `opengb` release binary and publishes it to GitHub Releases on a `v*` tag (a person pushes the tag — local-proof ruling); the version is single-sourced from the root `Cargo.toml`: (check: `python3 -c "import yaml;[yaml.safe_load(open(f)) for f in ('.github/workflows/ci.yml','.github/workflows/release.yml')]" && rm -rf /tmp/opencode/g3-clone && git clone -q . /tmp/opencode/g3-clone && cd /tmp/opencode/g3-clone && cargo build --release -q -p opengb && V=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2) && ./target/release/opengb --version | grep -q "$V"`)
- [x] M1 Headless state is exact (MVP) — tobu, libbet and RenegadeRush each: a 300-frame `--save-state` run continued in a new process by `--load-state --frames 300` ends with the same `--screenshot`, the same `--dump-state` report and the same `--log` lines for frames 300–600 as one 600-frame run; the item lands `checks/g3-m1.sh` red-first, whose script proves the libbet + RenegadeRush equalities and the `--log` equality for all three (tobu's PNG/`--dump-state`/`.sav` equality is already pinned by the `save-state` CHECKS bullet and `opengb/tests/save_state.rs` — not re-run here): (check: `./checks/g3-m1.sh`)
- [x] M2 F5/F9 work live — in a game `F5` writes `<ROM name>.state` next to the ROM and the status line says `STATE SAVED` ~2 s; `F9` returns to that exact moment (`STATE LOADED`, `NO STATE` when there is none); quit, relaunch, `F9` still returns to the spot; `--help` and the status line list `F5`, `F9` and `p`: (check: `./checks/g3-m2.sh`)
- [x] [ux] Save-state play — a fresh tester, blind to the author's notes, plays Tobu Tobu Girl in the terminal, presses `F5` mid-level, plays on, quits, relaunches and presses `F9`: back at that exact moment, status line confirming; the tester reports whether the save-state experience is what a person expects from this kind of product (no check: the play is the check)
- [x] fix: `.state` save-state files are not git-ignored while `.sav` files are — a person who presses `F5` leaves `<ROM>.state` beside the ROM untracked (`git status --porcelain` lists `roms/tobu.state`, `roms/libbet.state`), one `git add -A` away from committing it, against GOAL "Never commit `.sav` or `.state` files"; add `*.state` to `.gitignore` next to `*.sav` (check: git check-ignore -q roms/tobu.state)
- [x] [ux] re-check: `.state` files ignored — the save-state play that showed `roms/tobu.state`/`roms/libbet.state` untracked after F5, and the fix item's check; no other fault filed
- [x] M3 Bad states are refused — a state of another game, a cut-off file, changed bytes and a foreign format version each give one line saying what is wrong; in-game the game simply goes on, with `--load-state` exit code 1; never a panic, never a half-loaded game: (check: `./checks/g3-m3.sh`)
- [x] M4a Colour games render in colour — `cgb-acid2.gbc` (fetched per REFERENCES.md, sha1 c2514e74e80e10b5a6294ff49ece4ac58ca2ef0d) boots as CGB and draws its picture in colour: the headless `--screenshot` is a colour PNG and pixel-identical in colour to its `reference.png` (fetched per REFERENCES.md, 160x144) judged by the independent `checks/png.py cmp`; CGB mode (header $0143 CGB flag, CGB boot, colour PPU in `gb-core/src/ppu.rs`: BCPS/BCPD/OBPS/OBPD palettes, VRAM/OAM banks, BGP/OBP0/OBP1) lands with its red-first unit test in the same increment, and `checks/g3-m4a.sh` + its CHECKS.md bullet land: (check: `./checks/g3-m4a.sh`)
- [ ] M4b Double speed and Blargg `interrupt_time` pass — the double-speed switch (KEY1 $80 / STOP) and CGB interrupt timing land in gb-core, and `interrupt_time.gb` (fetched per REFERENCES.md, its `.s` source says what it measures) reports its pass over `--serial` at normal AND double speed; `checks/g3-m4b.sh` + its CHECKS.md bullet land: (check: `./checks/g3-m4b.sh`)
- [ ] M4c `misc/boot_regs-cgb` passes and the goal's M4 gate lands — Mooneye `misc/boot_regs-cgb.gb` (from the REFERENCES.md Mooneye zip via `checks/fetch-mooneye.sh`) passes headless with the serial pass bytes 3, 5, 8, 13, 21, 34 (`checks/run-mooneye.sh`), and `checks/g3-m4.sh` + its CHECKS.md bullet land, running every M4 leg — cgb-acid2 screenshot vs reference.png via `checks/png.py`, colour `--screenshot`, `interrupt_time` normal+double, `boot_regs-cgb` — without re-running earlier goals' ROM regressions (`ppu-reference`, `individual-all`, `all-in-one`, `instr-timing`, `timer`, `dma-interrupts` stay in their own CHECKS bullets and the DONE gate): (check: `./checks/g3-m4.sh`)
- [ ] M5 Geometrix plays in colour — starts, its title and play screens have the colours of the two upper pictures of its `screenshots.png`, arrows move the cursor / `X` swaps / `Enter` pauses, and a headless run renders without error with PC advancing in the dump: (check: `./checks/g3-m5.sh`)
- [ ] [ux] Colour play — a fresh tester, blind to the author's notes, plays Geometrix in the terminal in colour and reports whether a colour Game Boy game looks and plays the way a person expects from this kind of product (no check: the play is the check)
- [ ] M6 µCity starts and saves — starts (A=$11 at power-on), picture matches its screenshot1.png, Select opens the build menu, builds a road and a power plant, saves the city in the game, quits, relaunches and loads it back; the `.sav` written on quit matches the saved city: (check: `./checks/g3-m6.sh`)
- [ ] [ux] µCity play — a fresh tester, blind to the author's notes, starts a city in µCity, builds a road and a power plant from the build menu, saves the city in the game, quits, starts again and loads it, and reports whether the experience is what a person expects (no check: the play is the check)
- [ ] M7 States work in colour — M1's split/whole equality (same screenshot, same `--dump-state`, same `--log` lines for the second half) holds for ucity.gbc and geometrix.gbc. Per wiki/State of M7's common thread (judging at a fixed frame/screen the ROM had not reached): that cause is ruled out here — split==whole compares the same ROM at the same frame count, no fixed-phase premise (DIRECTION ruling); the cause this item removes is the colour state payload — wiki/Save States' verified payload lists no BCPS/BCPD/OBPS/OBPD, VRAM/OAM banks, SVBK or double speed, so M4 must add them first; if that cause is right, a correct run shows byte-identical screenshots, `--dump-state` reports and `--log` tails for both colour ROMs: (check: `./checks/g3-m7.sh`)
- [ ] M8 Folder game list — `opengb` alone lists the folder's `.gb`/`.gbc` files with file name and cartridge title, sorted; Up/Down choose, `Enter` starts, `Esc`/`q` quit; no games in the folder or not run in a terminal: one line saying so and exit code 1: (check: `./checks/g3-m8.sh`)
- [ ] [ux] Game-list play — a fresh tester, blind to the author's notes, runs `opengb` in a folder of several games, starts one from the list without typing its name, plays it and quits, and reports whether the list is what a person expects (no check: the play is the check)
- [ ] M9 Ship the goal locally — minor version bump (root `Cargo.toml` → `0.3.0`, `--version` prints it), `ci.yml` runs the headless outcome legs (g3-m1/m3/m4/m7) with the ROMs downloaded from their REFERENCES.md URLs, `release.yml` publishes `opengb` on a `v*` tag (a person pushes the tag — local-proof ruling), CHANGELOG has a `## 0.3.0` section listing save states, Game Boy Color and the game list; the `version_bump` test's pin moves to `0.3.0` in the same increment so the old CHECKS entry stays green: (check: `cargo build --release -q -p opengb && ./target/release/opengb --version | grep -q '0\.3\.0' && grep -q '^## 0\.3\.0' CHANGELOG.md && grep -q 'g3-m' .github/workflows/ci.yml && python3 -c "import yaml;[yaml.safe_load(open(f)) for f in ('.github/workflows/ci.yml','.github/workflows/release.yml')]"`)
- [ ] [devops] Release prep: README covers every user-facing feature of GOAL.md (save states incl. `--save-state`/`--load-state`/F5/F9 and what they do to the `.sav`, colour games, the game list), CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code (check: `grep -q "## $(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)" CHANGELOG.md && grep -q -- '--save-state' README.md && grep -q -- '--load-state' README.md && grep -q 'F5' README.md && grep -q 'F9' README.md && grep -q '\.sav' README.md && grep -qi 'colour' README.md && grep -qi 'game list' README.md`)
- [ ] M10 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects (no check: the play is the check)
