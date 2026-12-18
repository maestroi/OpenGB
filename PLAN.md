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

- [x] M5b All 11 individual CPU tests print `Passed` (check: ./checks/fetch-test-roms.sh && for f
  in test-roms/cpu_instrs/individual/*.gb; do cargo run -q -p gb-cli -- --headless --serial "$f" |
  grep -q Passed || exit 1; done && echo all-11-individuals-passed)
- [x] M5 CPU tests pass: `cpu_instrs.gb` — all 11 tests in one ROM, so MBC1 banking, interrupts and
  the serial protocol (char to SB $FF01, then $81 to SC $FF02) — prints each test's number and
  `ok` and ends reporting all passed (exact last line looked up by running it) (check:
  ./checks/m5.sh)
- [x] M6 Timing test passes: TIMA/TMA/TAC, and `instr_timing.gb` reports that it passed over
  serial (exact text looked up by running it) (check: ./checks/m6.sh)
- [x] M7a `--log FILE` writes Gameboy Doctor lines: one per executed instruction, before it runs,
  `A:.. F:.. B:.. C:.. D:.. E:.. H:.. L:.. SP:.. PC:.. PCMEM:..,..,..,..`, and LY reads $90 in log
  mode only (check: cargo run -q -p gb-cli -- --headless --log /tmp/opencode/m7a.log
  roms/dmg-acid2.gb && head -1 /tmp/opencode/m7a.log | grep -qE '^A:[0-9A-F]{2} F:[0-9A-F]{2}
  B:[0-9A-F]{2} C:[0-9A-F]{2} D:[0-9A-F]{2} E:[0-9A-F]{2} H:[0-9A-F]{2} L:[0-9A-F]{2}
  SP:[0-9A-F]{4} PC:[0-9A-F]{4} PCMEM:[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2}')
- [x] M7 Logs match Gameboy Doctor: for every individual ROM, `--log` output is identical to
  `gameboy-doctor LOGFILE cpu_instrs N` (`openloop firstdiff` shows no difference);
  gameboy-doctor is cloned and built into git-ignored `test-roms/` (check: ./checks/m7.sh)
- [x] M8a Libbet boots to its start screens in the terminal — the copyright screen, then the
  title/instructions screen ("Libbet and the Magic Floor v0.08 … Direction: Roll … Start: play";
  v0.08 has no fancy title screen per its release notes; both seen in headless frames 300/600) —
  and not a white screen (check: printf 'wait LIBBET\nkey Escape\nended\n' | openloop play
  --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb && cargo test -q -p gb-core --test
  libbet_title) — openloop's wait is case-sensitive and the on-screen title is tile graphics, so
  the literal is LIBBET (the status line); the rendered content is pinned by libbet_title
- [x] M8 Libbet plays in terminal (MVP) — rework the MVP gate as a whole (the area already took
  several fixes: M8a's STAT mask, then this rung's literal/pace/roll-key fixes, and attempt 1 was
  rejected because its new libbet_play test passed on the pre-change code): module checks/m8.sh
  (+ gb-core/tests/libbet_play.rs as the headless proxy) must have Libbet play end to end —
  title screen, then the tutorial floor "Closet" with four-shade tiles; roll with arrows, jump
  with X + an arrow (an invalid-move no-op on the closet), buttons together work as on the real
  console, A+B+Select+Start during play resets to the title (openloop `--pace 0`: the default
  100 ms paces the four keys past the 250 ms hold so they never overlap), Esc quits clean;
  headless proxy: launch, jump on the tutorial floor, capture the screen, quit cleanly. m8.sh's
  two `wait Libbet` literals are red today (step 1 "not on screen after 10s", rc1): the on-screen
  title is tile graphics and only the status line carries ASCII (uppercase LIBBET), so the
  script's waits read LIBBET. Every test added must fail first on the pre-change tree; if the
  play behavior already exists, the gate script's own rc1→rc0 is the proof and no passing-first
  test ships (check: ./checks/m8.sh)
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
