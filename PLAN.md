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
- **Tool item + M7 cause refresh (this run).** The last 3 sessions' 81 hand
  `python3 -`/`python3 ` calls decoded state/log output while debugging M4a
  (no helper reads a `.state` file), so one `tool:` item lands
  `tools/stateinfo/stateinfo.py` above M4b. The M7 item's payload-gap cause
  is refreshed to the post-M4a fact (v3 carries VRAM/WRAM banks, CRAM, SPD,
  VDMA; the wiki/Save States list is pre-M4a) — its split==whole check and
  the M4b/M4c→M7 order are unchanged. No fix/re-verify items: the loop
  recorded 118 pass / 0 fail and the three never-run checks are archived
  `- [x]` items whose outputs planning does not need.
- **M4c `boot_regs-cgb` ruled away, item deleted (this run).** GOAL outcome 4's
  "Mooneye's `misc/boot_regs-cgb` pass" contradicts GOAL's own clauses and no
  build can meet it, so the M4c item is deleted. Derivation, quoting the lines
  it uses and counting every way GOAL allows to tell the two ROMs apart:
  `misc/boot_regs-cgb.gb` and `acceptance/boot_regs-dmgABC.gb` both carry
  `$0143=0` with identical boot-relevant header fields (title `mooneye-gb `,
  type/size/RAM/destination `00 00 00 01`, licensee/version — verified from the
  ROM bytes; only the header-checksum byte `$014E` differs, and it is no boot
  input GOAL keys on). GOAL line 24: "Without bit 7 the game is grey only" →
  both run in grey mode. GOAL line 25: "In grey mode the start values stay as
  they are now" → the DMG set dmgABC asserts, which GOAL line 16 ("all test ROMs
  of the earlier goals still pass", the `dma-interrupts` DONE-gate bullet runs
  dmgABC through the same flag-less `run-mooneye.sh`) requires to keep passing.
  boot_regs-cgb demands the CGB-compat set (A=$11 F=$80 C=$00 E=$08 H=$00
  L=$7C) for that same `$0143=0` input. Every distinguishing way fails: `$0143`
  bit 7 is 0 on both; a grey/colour console choice is a non-goal (line 50) and
  exists in no GOAL fact; the boot ROM is a non-goal (line 50); the remaining
  header fields are identical; keying on the ROM's own code is not a hardware
  input GOAL allows (wiki/Mooneye Boot Regs rules it out). The CGB-compat boot
  values the clause wanted are already pinned by M4a's `cgb_boot` unit test
  (CHECKS `g3-m4a`), so nothing is lost. The M4 gate is discharged by the landed
  `g3-m4a` + `g3-m4b` CHECKS bullets plus the DONE gate's earlier-ROM
  regressions; a separate `checks/g3-m4.sh` would only re-run those (an item's
  check tests only what it adds), so none is landed. This rules away a
  self-contradictory GOAL clause by derivation — it does NOT lower the clause to
  our build's number, and the other M4 legs keep their strict checks.

- [x] [ux] re-check: `.state` files ignored — the save-state play that showed `roms/tobu.state`/`roms/libbet.state` untracked after F5, and the fix item's check; no other fault filed
- [x] M3 Bad states are refused — a state of another game, a cut-off file, changed bytes and a foreign format version each give one line saying what is wrong; in-game the game simply goes on, with `--load-state` exit code 1; never a panic, never a half-loaded game: (check: `./checks/g3-m3.sh`)
- [x] M4a Colour games render in colour — `cgb-acid2.gbc` (fetched per REFERENCES.md, sha1 c2514e74e80e10b5a6294ff49ece4ac58ca2ef0d) boots as CGB and draws its picture in colour: the headless `--screenshot` is a colour PNG and pixel-identical in colour to its `reference.png` (fetched per REFERENCES.md, 160x144) judged by the independent `checks/png.py cmp`; CGB mode (header $0143 CGB flag, CGB boot, colour PPU in `gb-core/src/ppu.rs`: BCPS/BCPD/OBPS/OBPD palettes, VRAM/OAM banks, BGP/OBP0/OBP1) lands with its red-first unit test in the same increment, and `checks/g3-m4a.sh` + its CHECKS.md bullet land: (check: `./checks/g3-m4a.sh`)
- [x] tool: `tools/stateinfo/stateinfo.py` decodes and compares OGBS save-state files — the last 3 sessions spent 81 hand `python3 -`/`python3 ` calls decoding state/log output while debugging M4a, and M7's payload equality will need field-level state compares no existing helper does (`tools/disasm` disassembles ROMs, `checks/png.py` compares PNGs, `--dump-state` dumps the live machine, none reads a `.state` file): standalone python3 tool (never part of the build), `python3 tools/stateinfo/stateinfo.py STATE [STATE2]` prints the header (OGBS magic, format version, payload length, checksum verdict) and the tagged payload fields, and with two files prints `identical` or the first differing field; usage noted in TOOLS.md: (check: `cargo build -q -p opengb && ./target/debug/opengb --headless --frames 10 --save-state /tmp/opencode/si1.state roms/tobu.gb && ./target/debug/opengb --headless --frames 20 --save-state /tmp/opencode/si2.state roms/tobu.gb && python3 tools/stateinfo/stateinfo.py /tmp/opencode/si1.state /tmp/opencode/si2.state | grep -q differ && python3 tools/stateinfo/stateinfo.py /tmp/opencode/si1.state /tmp/opencode/si1.state | grep -q identical`)
- [x] M4b Double speed and Blargg `interrupt_time` pass — the double-speed switch (KEY1 $80 / STOP) and CGB interrupt timing land in gb-core, and `interrupt_time.gb` (fetched per REFERENCES.md, its `.s` source says what it measures) reports its pass over `--serial` at normal AND double speed; `checks/g3-m4b.sh` + its CHECKS.md bullet land: (check: `./checks/g3-m4b.sh`)
- [x] M5 Geometrix plays in colour — starts, its title and play screens have the colours of the two upper pictures of its `screenshots.png`, arrows move the cursor / `X` swaps / `Enter` pauses, and a headless run renders without error with PC advancing in the dump: (check: `./checks/g3-m5.sh`)
- [ ] [ux] Colour play — a fresh tester, blind to the author's notes, plays Geometrix in the terminal in colour and reports whether a colour Game Boy game looks and plays the way a person expects from this kind of product (no check: the play is the check)
- [ ] M6 µCity starts and saves — starts (A=$11 at power-on), picture matches its screenshot1.png, Select opens the build menu, builds a road and a power plant, saves the city in the game, quits, relaunches and loads it back; the `.sav` written on quit matches the saved city: (check: `./checks/g3-m6.sh`)
- [ ] [ux] µCity play — a fresh tester, blind to the author's notes, starts a city in µCity, builds a road and a power plant from the build menu, saves the city in the game, quits, starts again and loads it, and reports whether the experience is what a person expects (no check: the play is the check)
- [ ] M7 States work in colour — M1's split/whole equality (same screenshot, same `--dump-state`, same `--log` lines for the second half) holds for ucity.gbc and geometrix.gbc. Per wiki/State of M7's common thread (judging at a fixed frame/screen the ROM had not reached): that cause is ruled out here — split==whole compares the same ROM at the same frame count, no fixed-phase premise (DIRECTION ruling); the cause this item removes is the remaining colour state-payload gap — wiki/Save States' payload list predates M4a (it still says version 2); M4a's v3 already carries VRAM/WRAM banks, CRAM, SPD, VDMA (CHECKS `g3-m4a`), so what is unverified is the rest of the colour fields (palette-index/BCPS–OBPD access state, SVBK, the double-speed behaviour M4b lands) — M4b is landed and verified (`g3-m4b`) and M4c is ruled away (boot_regs-cgb, ruling above), so verifying these remaining colour fields falls to M7; if that cause is right, a correct run shows byte-identical screenshots, `--dump-state` reports and `--log` tails for both colour ROMs: (check: `./checks/g3-m7.sh`)
- [ ] M8 Folder game list — `opengb` alone lists the folder's `.gb`/`.gbc` files with file name and cartridge title, sorted; Up/Down choose, `Enter` starts, `Esc`/`q` quit; no games in the folder or not run in a terminal: one line saying so and exit code 1: (check: `./checks/g3-m8.sh`)
- [ ] [ux] Game-list play — a fresh tester, blind to the author's notes, runs `opengb` in a folder of several games, starts one from the list without typing its name, plays it and quits, and reports whether the list is what a person expects (no check: the play is the check)
- [ ] M9 Ship the goal locally — minor version bump (root `Cargo.toml` → `0.3.0`, `--version` prints it), `ci.yml` runs the headless outcome legs (g3-m1/m3/m4a/m4b/m7) with the ROMs downloaded from their REFERENCES.md URLs, `release.yml` publishes `opengb` on a `v*` tag (a person pushes the tag — local-proof ruling), CHANGELOG has a `## 0.3.0` section listing save states, Game Boy Color and the game list; the `version_bump` test's pin moves to `0.3.0` in the same increment so the old CHECKS entry stays green: (check: `cargo build --release -q -p opengb && ./target/release/opengb --version | grep -q '0\.3\.0' && grep -q '^## 0\.3\.0' CHANGELOG.md && grep -q 'g3-m' .github/workflows/ci.yml && python3 -c "import yaml;[yaml.safe_load(open(f)) for f in ('.github/workflows/ci.yml','.github/workflows/release.yml')]"`)
- [ ] [devops] Release prep: README covers every user-facing feature of GOAL.md (save states incl. `--save-state`/`--load-state`/F5/F9 and what they do to the `.sav`, colour games, the game list), CHANGELOG.md has this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md match the code (check: `grep -q "## $(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)" CHANGELOG.md && grep -q -- '--save-state' README.md && grep -q -- '--load-state' README.md && grep -q 'F5' README.md && grep -q 'F9' README.md && grep -q '\.sav' README.md && grep -qi 'colour' README.md && grep -qi 'game list' README.md`)
- [ ] M10 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the way the README says and uses it like a first-time person (for a game: plays it), and judges whether it is what such a person expects (no check: the play is the check)
