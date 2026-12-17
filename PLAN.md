# PLAN.md — gb-cli

## Shape of the ladder (how the required order maps onto ACCEPTANCE.md)

- **Walking skeleton = M1–M4**: the thinnest path through every module of ARCHITECTURE.md —
  `cartridge → cpu → mmu → ppu → gb` (gb-core) then `main`/`term` (gb-cli) — from a ROM on disk
  to what the user sees: M1 builds, M2 shows the cartridge header, M3a/M3b/M3 draw the picture
  headless, M4 shows it in the terminal. From M4 on the product runs end to end.
- **Deepening correctness = M5–M7**: the CPU test ROMs, instruction timing, Gameboy Doctor-exact
  logs.
- **MVP = M8** (ACCEPTANCE marks it "(MVP)"): a real program — Libbet — runs and is played in the
  intended frontend (the terminal). ACCEPTANCE's ladder places the MVP after the correctness
  rungs, and items follow ACCEPTANCE's milestone order.
- **Polish and exact conformance = M9 + Release prep**, then **M10** the release play.
- Labels: every item carries the ACCEPTANCE.md milestone it delivers (the item that completes
  ACCEPTANCE M4 is `M4`); steps on the way to a milestone carry that milestone plus a letter
  (`M3a`, `M3b`, then `M3`). Items are never numbered in plan order. Checks/devops/ux items serve
  no single milestone and carry no M label.
- Checks: the [checks] increment builds `checks/m1.sh … checks/m9.sh`, one small script per
  ACCEPTANCE milestone; each exits 0 exactly when its milestone is met, and none tests PLAN.md or
  the loop's own files. Milestone items are proven by running their script; rung checks are inline
  shell commands. No check requires a person's action.
- **Ruling (tags / releases / merges)**: GOAL.md's "Done means" and ACCEPTANCE M9 speak of pushing
  a `v*` tag and a published GitHub Release; a person merges and pushes tags, so no check may
  require one. The release is proved locally instead: the release workflow exists, parses and
  declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints
  it. CHECKS.md does not exist yet, so no old check is retired; any future check asking for a tag,
  release or merge is rewritten to this local proof.
- Test data: `roms/dmg-acid2.gb` (MIT) + `roms/libbet.gb` (zlib) + `roms/LICENSES.md` are
  committed; Blargg ROMs and `reference-dmg.png` are downloaded at test time into a git-ignored
  `test-roms/` (the [checks] increment adds it to .gitignore) from their REFERENCES.md URLs with
  the recorded sha1s; `gameboy-doctor` (MIT) is cloned and built into `test-roms/` for M7. Build
  output and binaries never get committed.
- UX groups: skeleton M1–M4 gets [ux] #1 (M4 is the first milestone that gives a person something
  to use as intended — a real program playing in the intended frontend); deepening+MVP M5–M8 gets
  [ux] #2 (Libbet plays); the M9/release-prep phase ends in the M10 release play itself.

## Items

- [x] [checks] Build one check script per ACCEPTANCE.md milestone — `checks/m1.sh … checks/m9.sh`
  plus a sha1-verified downloader `checks/fetch-test-roms.sh` (into git-ignored `test-roms/`, added
  to .gitignore) and a small PNG helper `checks/png.py`; each `mN.sh` runs its milestone's
  acceptance check and exits 0 exactly when that milestone is met; nothing tests PLAN.md or the
  loop's own files (check: for f in checks/m?.sh; do test -x "$f" || exit 1; done && test
  "$(ls checks/m?.sh | wc -l)" = 9 && echo checks-ready)
- [x] M1 Workspace builds clean: cargo workspace with `gb-core` (pure, no I/O, no unsafe) and
  `gb-cli` exists and builds; the verify.sh gate passes (check: ./checks/m1.sh)
- [x] M3a Wire the whole stack end to end (the CLI is a stub today — it only prints
  "workspace skeleton"): `gb-cli/src/main.rs` parses `--headless`/`--frames`/`--screenshot`
  and drives `gb-core`'s `gb.rs` (`new`/`step`/`frame_buffer`) over `cpu.rs`/`mmu.rs`/`ppu.rs`
  from the post-boot state (PC=$0100), saving the 160×144 framebuffer as a PNG (the picture
  may still be blank) (check: cargo run -q -p gb-cli -- --headless --frames 3 --screenshot
  /tmp/opencode/m3a.png roms/dmg-acid2.gb && test -s /tmp/opencode/m3a.png)
- [x] [devops] CI and release pipeline near the start: `.github/workflows/ci.yml` on push + PR
  (build, tests, clippy, fmt) and `release.yml` that on a `v*` tag builds the linux x86_64 binary
  and publishes a GitHub Release with the CHANGELOG section as notes (the tag push itself is a
  person's action, never a check); a fresh clone builds; the version is single-sourced in the root
  Cargo.toml (check: rm -rf /tmp/opencode/fresh && git clone -q . /tmp/opencode/fresh && cargo
  build --manifest-path /tmp/opencode/fresh/Cargo.toml && python3 -c "import yaml,glob;
  fs=sorted(glob.glob('.github/workflows/*.yml')); assert fs, 'no workflows';
  [yaml.safe_load(open(f)) for f in fs]; print('parsed:', fs)" && grep -qE 'v\*|tags'
  .github/workflows/release.yml && echo pipeline-ok)
- [x] M2 Info mode reads cartridges: `--info ROM` prints the title ($0134–$0143, $00-padded,
  $0143 colour-flag case), the type by name, ROM/RAM sizes and header-checksum validity for
  dmg-acid2, cpu_instrs and libbet; a missing file, a file too small to be a cartridge, or an
  unsupported type each print one line and exit 1, never panic (check: ./checks/m2.sh)
- [x] M3b The PPU draws acid2's picture: real tiles and shades appear, not a blank frame (check:
  cargo run -q -p gb-cli -- --headless --frames 60 --screenshot /tmp/opencode/m3b.png
  roms/dmg-acid2.gb && ! python3 checks/png.py /tmp/opencode/m3b.png | grep -q "^blank")
- [x] M3 Headless screenshot matches reference: dmg-acid2's final picture (N per its README) is
  pixel-identical to `reference-dmg.png`, only shades #FFFFFF/#AAAAAA/#555555/#000000 (check:
  ./checks/m3.sh)
- [ ] M4 Terminal shows the game: the 160×144 framebuffer drawn with half-block characters (2 GB
  rows per terminal row) plus a status line with the cartridge title and keys, at ~59.7 frames/s;
  arrows=Control Pad, X=A, Z=B, Enter=Start, Backspace=Select; Esc/q quits leaving the terminal as
  found; a terminal under 160×73 prints one line naming the size needed, no broken picture (check:
  ./checks/m4.sh)
- [ ] [ux] First real use: a tester blind to the author's notes runs the real product like a user —
  `gb-cli roms/dmg-acid2.gb` in a real terminal at least 160×73, watches the picture run at speed,
  presses the keys, quits with Esc and q, tries a too-small terminal — and judges the experience a
  person expects from a terminal Game Boy, not only the milestone, then reports what is off (the
  play is the check)
- [ ] M5a First individual CPU test passes (simplest ground truth first): `01-special` prints
  `Passed` over serial (if another individual needs fewer instructions, that one — the check is
  "the first individual test passes") (check: ./checks/fetch-test-roms.sh && cargo run -q -p
  gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed)
- [ ] M5b All 11 individual CPU tests print `Passed` (check: ./checks/fetch-test-roms.sh && for f
  in test-roms/cpu_instrs/individual/*.gb; do cargo run -q -p gb-cli -- --headless --serial "$f" |
  grep -q Passed || exit 1; done && echo all-11-individuals-passed)
- [ ] M5 CPU tests pass: `cpu_instrs.gb` — all 11 tests in one ROM, so MBC1 banking, interrupts and
  the serial protocol (char to SB $FF01, then $81 to SC $FF02) — prints each test's number and
  `ok` and ends reporting all passed (exact last line looked up by running it) (check:
  ./checks/m5.sh)
- [ ] M6 Timing test passes: TIMA/TMA/TAC, and `instr_timing.gb` reports that it passed over
  serial (exact text looked up by running it) (check: ./checks/m6.sh)
- [ ] M7a `--log FILE` writes Gameboy Doctor lines: one per executed instruction, before it runs,
  `A:.. F:.. B:.. C:.. D:.. E:.. H:.. L:.. SP:.. PC:.. PCMEM:..,..,..,..`, and LY reads $90 in log
  mode only (check: cargo run -q -p gb-cli -- --headless --log /tmp/opencode/m7a.log
  roms/dmg-acid2.gb && head -1 /tmp/opencode/m7a.log | grep -qE '^A:[0-9A-F]{2} F:[0-9A-F]{2}
  B:[0-9A-F]{2} C:[0-9A-F]{2} D:[0-9A-F]{2} E:[0-9A-F]{2} H:[0-9A-F]{2} L:[0-9A-F]{2}
  SP:[0-9A-F]{4} PC:[0-9A-F]{4} PCMEM:[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2}')
- [ ] M7 Logs match Gameboy Doctor: for every individual ROM, `--log` output is identical to
  `gameboy-doctor LOGFILE cpu_instrs N` (`openloop firstdiff` shows no difference);
  gameboy-doctor is cloned and built into git-ignored `test-roms/` (check: ./checks/m7.sh)
- [ ] M8a Libbet boots to its title screen in the terminal (check: printf 'wait Libbet\nkey
  Escape\nended\n' | openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb) —
  title text as the ROM prints it; the literal is adjusted if the title reads differently
- [ ] M8 Libbet plays in terminal (MVP): title screen then the tutorial floor "Closet" with
  four-shade tiles; roll with arrows, jump with X + an arrow, buttons together work as on the real
  console, A+B+Select+Start during play resets; headless proxy: launch, jump on the tutorial
  floor, capture the screen, quit cleanly (check: ./checks/m8.sh)
- [ ] [ux] Second real use: a tester blind to the author's notes plays Libbet in the real terminal
  like a first-time person — title, tutorial floor, rolling, jumping, the reset combo — and judges
  whether it feels like the game its README describes, then reports (the play is the check)
- [ ] M9 CI, release and README: ci.yml runs build/tests/clippy/fmt plus outcomes 1–3 and 5
  headless (test ROMs downloaded from their REFERENCES.md URLs); README covers install, keys,
  `--info`, the headless options and the supported cartridge types; the release stays a local
  proof (check: ./checks/m9.sh)
- [ ] [devops] Release prep: README covers every user-facing feature of GOAL.md, CHANGELOG.md has
  this goal's section for a version newer than the last release, ARCHITECTURE.md and TRY-IT.md
  match the code (check: v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1) &&
  test -n "$v" && grep -qE "^#+ .*$v" CHANGELOG.md && echo changelog-ok)
- [ ] M10 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the
  way the README says and uses it like a first-time person (plays it), and judges whether it is
  what such a person expects (no check: the play is the check)
