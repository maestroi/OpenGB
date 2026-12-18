# Plan archive (finished increments moved out of PLAN.md)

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

## Items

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

## Items

- [x] M3 Headless screenshot matches reference: dmg-acid2's final picture (N per its README) is
  pixel-identical to `reference-dmg.png`, only shades #FFFFFF/#AAAAAA/#555555/#000000 (check:
  ./checks/m3.sh)
- [x] M4 Terminal shows the game: the 160×144 framebuffer drawn with half-block characters (2 GB
  rows per terminal row) plus a status line with the cartridge title and keys, at ~59.7 frames/s;
  arrows=Control Pad, X=A, Z=B, Enter=Start, Backspace=Select; Esc/q quits leaving the terminal as
  found; a terminal under 160×73 prints one line naming the size needed, no broken picture (check:
  ./checks/m4.sh)

## Items

- [x] [ux] First real use: a tester blind to the author's notes runs the real product like a user —
  `gb-cli roms/dmg-acid2.gb` in a real terminal at least 160×73, watches the picture run at speed,
  presses the keys, quits with Esc and q, tries a too-small terminal — and judges the experience a
  person expects from a terminal Game Boy, not only the milestone, then reports what is off (the
  play is the check)
- [x] M5a First individual CPU test passes (simplest ground truth first): `01-special` prints
  `Passed` over serial (if another individual needs fewer instructions, that one — the check is
  "the first individual test passes") (check: ./checks/fetch-test-roms.sh && cargo run -q -p
  gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed)

## Items

- [x] M5b All 11 individual CPU tests print `Passed` (check: ./checks/fetch-test-roms.sh && for f
  in test-roms/cpu_instrs/individual/*.gb; do cargo run -q -p gb-cli -- --headless --serial "$f" |
  grep -q Passed || exit 1; done && echo all-11-individuals-passed)
- [x] M5 CPU tests pass: `cpu_instrs.gb` — all 11 tests in one ROM, so MBC1 banking, interrupts and
  the serial protocol (char to SB $FF01, then $81 to SC $FF02) — prints each test's number and
  `ok` and ends reporting all passed (exact last line looked up by running it) (check:
  ./checks/m5.sh)

## Items

- [x] M6 Timing test passes: TIMA/TMA/TAC, and `instr_timing.gb` reports that it passed over
  serial (exact text looked up by running it) (check: ./checks/m6.sh)
- [x] M7a `--log FILE` writes Gameboy Doctor lines: one per executed instruction, before it runs,
  `A:.. F:.. B:.. C:.. D:.. E:.. H:.. L:.. SP:.. PC:.. PCMEM:..,..,..,..`, and LY reads $90 in log
  mode only (check: cargo run -q -p gb-cli -- --headless --log /tmp/opencode/m7a.log
  roms/dmg-acid2.gb && head -1 /tmp/opencode/m7a.log | grep -qE '^A:[0-9A-F]{2} F:[0-9A-F]{2}
  B:[0-9A-F]{2} C:[0-9A-F]{2} D:[0-9A-F]{2} E:[0-9A-F]{2} H:[0-9A-F]{2} L:[0-9A-F]{2}
  SP:[0-9A-F]{4} PC:[0-9A-F]{4} PCMEM:[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2}')

## Items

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

## Items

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

## Items

- [x] [ux] Second real use: a tester blind to the author's notes plays Libbet in the real terminal
  like a first-time person — title, tutorial floor, rolling, jumping, the reset combo — and judges
  whether it feels like the game its README describes, then reports (the play is the check)

## Items

- [x] M9 CI, release and README: ci.yml runs build/tests/clippy/fmt plus outcomes 1–3 and 5
  headless (test ROMs downloaded from their REFERENCES.md URLs); README covers install, keys,
  `--info`, the headless options and the supported cartridge types; the release stays a local
  proof (check: ./checks/m9.sh)
