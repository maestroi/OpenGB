# Save States

Goal 3 headless save states (`--save-state FILE` / `--load-state FILE`).

- **File format (verified, our build)**: `OGBS` magic + u16 LE format
  version (currently 1) + payload = `Gb::save_state()` bytes, written
  atomically (temp file + rename) so a crash never destroys the previous
  state (GOAL "Conventions").
- **Payload (verified)**: CPU registers + IME/halted/ei_delay + deferred
  timer access, then MMU (VRAM/WRAM/HRAM/IO/OAM, IE, sys counter,
  timer_prev/reload_in, buttons, serial state, mapper registers, cart
  RAM, DMA progress, ppu_mode), then PPU (line_cycles, ly, frame,
  colors, window_line, wy_latched, mode), then the log skip flag. ROM,
  mapper kind and log_mode come from the cartridge/CLI, not the file.
- **Refusals (verified, our build)**: cartridge-title mismatch →
  `state is from another game` (rc 1); cut-off file → `state file is
  cut off`; trailing bytes/unknown tags → one line. Never a panic.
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
- M2 adds live `F5`/`F9` on top of this payload; M3 owns the refusal
  UX; the format version is the hook for "another version's states"
  refusals.
- **M2 (verified, our build)**: live `F5`/`F9` in `term.rs` — `F5`
  writes `statefile::state_path()` (`<ROM name>.state` beside the ROM; **verified**: `*.state` git-ignored next to `*.sav` — `git check-ignore -q roms/tobu.state` rc 0 after the fix item, rc 1 before)
  and the status line says `STATE SAVED` ~2 s; `F9` loads it
  (`STATE LOADED`) or says `NO STATE` when the file is missing; quit +
  relaunch + `F9` returns to the exact moment (picture cmp-equal).
  `--help` and the status line list `F5`, `F9` and `p` (GOAL). The OGBS
  file I/O moved to the shared `statefile.rs` module (main + term);
  corrupt/refused states stay silent in-game until M3.
  `./checks/g3-m2.sh` (CHECKS `g3-m2`), red first on the old build
  (`wait STATE SAVED` not on screen, rc 1).
