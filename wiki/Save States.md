# Save States

Goal 3 headless save states (`--save-state FILE` / `--load-state FILE`).

- **File format (verified, our build)**: `OGBS` magic + u16 LE format
  version (3 since M4a; 2 since M3) + u32 LE payload length + u32 LE
  FNV-1a checksum
  of the payload + payload = `Gb::save_state()` bytes, written
  atomically (temp file + rename) so a crash never destroys the previous
  state (GOAL "Conventions"). A version-1 file is a foreign version,
  refused with the version line.
- **Payload (verified)**: CPU registers + IME/halted/ei_delay + deferred
  timer access, then MMU (VRAM/WRAM/HRAM/IO/OAM, IE, sys counter,
  timer_prev/reload_in, buttons, serial state, mapper registers, cart
  RAM, DMA progress, ppu_mode; since M4a also CRAM (2×64 B), BGDPI/OBDPI,
  SPD/double-speed, VDMA (src/dst/left/active/hdma/report) and stop
  pause), then PPU (line_cycles, ly, frame,
  colors, rgb, window_line, wy_latched, mode), then the log skip flag. ROM,
  mapper kind and log_mode come from the cartridge/CLI, not the file.
- **Decoder tool (verified, our build)**: `tools/stateinfo/stateinfo.py
  STATE [STATE2]` prints the header (magic, version, payload length,
  FNV-1a verdict) and the tagged payload fields; two files → `identical`
  or the first differing field. Decodes the v3 layout in gb-core
  write_state order; trap found while building it: WRAM is 8×0x1000
  (0x8000), not 0x2000 — a mis-sized blob shows up as `<trailing>`
  bytes, and the payload total can still match by coincidence (WRAM
  +24576, cart RAM −24576 cancel). Second trap (QA-found, fixed):
  cpu.rs write_state emits `a,f,b,c,d,e,h,l` (f second, and
  cpu.rs:414 `f = z<<7|n<<6|h<<5|c<<4` so f's low nibble is always 0)
  and WriteInc (kind 7) writes value before delta (cpu.rs:193-197);
  test_stateinfo.py now pins both against those source facts.
- **Refusals (verified, our build; M3)**: cartridge-title mismatch →
  `state is from another game` (rc 1); cut-off file → `state file is
  cut off`; changed bytes → `state file is damaged (checksum mismatch)`
  (the length + checksum header); foreign version → `state format
  version N, this build writes 2`; trailing bytes/unknown tags → one
  line. Never a panic. In-game, `F9` on a bad state shows
  `STATE REFUSED: <line>` (~2 s) and the game goes on.
- **Atomic load (verified, our build; M3)**: `Gb::load_state` keeps the
  pre-load moment as its own `save_state()` bytes and re-applies them on
  any `Err` — a refused load never leaves a half-loaded machine
  (`opengb/tests/m3_bad_states.rs`).
- **Battery (verified)**: the state carries the cartridge RAM of that
  moment and restores after the `.sav` load, so the `.sav` written at
  end of run is the restored one (GOAL "Facts about the target").
- **Exactness (verified, our build)**: split 300+load+300 run ends
  byte-identical (PNG, `--dump-state`, `.sav`) to one 600-frame run;
  load-then-save@600 == whole-save@600 byte-for-byte
  (`opengb/tests/save_state.rs`, CHECKS `save-state`).
- **Caution**: tobu's logo is static and the CPU halts between
  interrupts, so PNG/dump-state alone cannot distinguish frame counts
  near boot (300+100 shows `identical` to 600); state-file bytes can.
- Frame/input numbering counts from the loaded moment (GOAL);
  `--load-state` works in terminal mode too (term::run → play_loop).
- **M1 (verified, our build)**: the split==whole equality also holds for
  libbet and RenegadeRush (PNG + `--dump-state` + `--log` tail) and the
  `--log` tail equality for tobu — `./checks/g3-m1.sh` (CHECKS `g3-m1`),
  each leg in its own directory so no `.sav` leaks between legs (a loaded
  battery RAM changes the game: sharing a dir made RenegadeRush's save-run
  diverge at log line 51849). Red seen on wrong input: truncated state
  (`state file is cut off`, rc 1) and a 299-frame split (log tail fails).
  CI runs the script (GOAL "Done means" outcome 1).
- M2 adds live `F5`/`F9` on top of this payload; M3 owned the refusal
  UX (landed, below); the format version is the hook for "another
  version's states" refusals.
- **M2 (verified, our build)**: live `F5`/`F9` in `term.rs` — `F5`
  writes `statefile::state_path()` (`<ROM name>.state` beside the ROM; **verified**: `*.state` git-ignored next to `*.sav` — `git check-ignore -q roms/tobu.state` rc 0 after the fix item, rc 1 before)
  and the status line says `STATE SAVED` ~2 s; `F9` loads it
  (`STATE LOADED`) or says `NO STATE` when the file is missing; quit +
  relaunch + `F9` returns to the exact moment (picture cmp-equal).
  `--help` and the status line list `F5`, `F9` and `p` (GOAL). The OGBS
  file I/O moved to the shared `statefile.rs` module (main + term);
  corrupt/refused states were silent in-game until M3.
  `./checks/g3-m2.sh` (CHECKS `g3-m2`), red first on the old build
  (`wait STATE SAVED` not on screen, rc 1).
- **M3 (verified, our build)**: bad states are refused politely —
  another game / cut-off / changed bytes (checksum) / foreign version
  each one line, rc 1, never a panic; in-game `F9` says
  `STATE REFUSED: …` and the game goes on with the machine untouched
  (atomic `load_state`). `./checks/g3-m3.sh` (CHECKS `g3-m3`), red on
  the old build (`changed bytes: exit code 0`); CI runs the headless
  legs (GOAL "Done means" outcome 3).
