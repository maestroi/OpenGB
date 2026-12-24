# Changelog

All user-facing changes to opengb, newest first. The release workflow
(`.github/workflows/release.yml`) publishes the section under `## <version>`
as the GitHub Release notes, and the pushed tag `v<version>` must match the
version in the root `Cargo.toml`.

## 0.2.0

- **Cartridges**: MBC3 and MBC5 banking now run (in addition to ROM ONLY and
  MBC1), including the RAM/battery variants (`MBC3+RAM+BATTERY`,
  `MBC5+RAM+BATTERY`, …); `--info` prints the type by name. The MBC3 clock
  registers hold what was written but are not emulated — they never tick.
  Proven headless by Mooneye's `emulator-only/mbc1/` and `emulator-only/mbc5/`
  suites.
- **Battery saves**: a cartridge whose type ends in `+BATTERY` writes its
  saved data to `<ROM name>.sav` next to the ROM on quit (and on the end of a
  `--headless` run) and loads it on the next start; a missing `.sav` is a
  fresh cartridge and a wrong-size one is a one-line warning, never a panic.
- **Pause**: `p` pauses and resumes; while paused the status line says
  `PAUSED` and the picture stays on screen.
- **Timing**: the CPU, timer and OAM DMA timing now pass Blargg's
  `mem_timing` (`Passed all tests` over serial) and Mooneye's acceptance
  timer, DMA and interrupt suites, at the Game Boy's own speed without
  drifting.
- **Rename**: the command is now `opengb` (binary, `--help`/`--version`
  and error messages, release asset); the old name is not kept as a
  second name.
- **Headless tools**: `--input PATH` applies a `<frame> <0xMASK>`
  button script to a headless run, and `--dump-state PATH` writes a
  `key=value` state report after the requested frames.
- **CI**: CI runs the Mooneye zip and Blargg's `mem_timing.gb` headless,
  downloaded in CI from their REFERENCES.md URLs, alongside the MBC Mooneye
  suites.

## 0.1.0

First release — the whole goal: a Game Boy (DMG, the original grey model)
emulator written from scratch in Rust (`gb-core` pure core + `gb-cli`
frontend, no unsafe, no emulation crates), played in a terminal over SSH.

- **Play in the terminal**: `gb-cli ROM` (any path) draws the 160×144 screen
  with half-block characters at the Game Boy's own speed (~59.7 fps) under a
  status line showing the cartridge title and the keys. Keys: arrows =
  Control Pad, `X` = A, `Z` = B, `Enter` = Start, `Backspace` = Select;
  buttons pressed together (A + a direction) work as on the real console;
  `Esc` or `q` quits and leaves the terminal as it was. A terminal smaller
  than 160×73 gets a one-line message naming the size it needs, never a
  broken picture.
- **Correctness, proven by the test ROMs**: all of Blargg's `cpu_instrs`
  tests pass (`Passed all tests` over `--serial`), `instr_timing` passes,
  the dmg-acid2 screenshot is pixel-identical to its `reference-dmg.png`,
  and `--log FILE` output matches Gameboy Doctor's, line for line, for all
  11 individual `cpu_instrs` ROMs.
- **A real game**: *Libbet and the Magic Floor* (zlib, ships in `roms/`)
  plays end to end — boot screens, then the tutorial floor: roll with the
  arrows, jump with `X` + an arrow, A+B+Select+Start resets to the title.
- **`gb-cli --info ROM`** prints the cartridge header — title, type by name,
  ROM/RAM sizes, checksum validity — and exits 0. A missing file, a file too
  small to be a cartridge, or an unsupported cartridge type gives a one-line
  error and exit 1, never a panic.
- **Headless, for checks**: `gb-cli --headless --frames N --screenshot
  out.png ROM` (default 4096 frames), `--serial` prints every serial byte to
  stdout, `--log FILE` writes one Gameboy Doctor line per instruction;
  `--help` and `--version` also exist.
- **Cartridge types**: ROM ONLY and MBC1 run (MBC1 banking implemented; RAM
  and battery writes ignored — save files are a non-goal). MBC3/MBC5 headers
  are recognized and `--info` reports them by name, but banking is not
  implemented, so multi-bank MBC3/MBC5 cartridges do not run.
- **Plumbing**: CI runs the repo gate plus the goal's outcome runs headless
  on every push and pull request; pushing a `v<version>` tag — which must
  match the version in the root `Cargo.toml` — builds the linux x86_64
  binary and publishes this section as the GitHub Release notes.
