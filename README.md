# OpenGB

A Game Boy (DMG — the original grey model) emulator you play in your
terminal, written from scratch in Rust: a cargo workspace with `gb-core`
(pure core, no I/O) and `opengb` (the frontend). See `GOAL.md` for the full
goal, `ARCHITECTURE.md` for the module map, and `TRY-IT.md` to check the
whole goal yourself, step by step.

## Install

**From the Releases page:** when a `v*` tag is pushed, the release
workflow (`.github/workflows/release.yml`) builds the linux x86_64
binary and publishes a GitHub Release named for that tag, with that
version's `CHANGELOG.md` section as the notes. The tag must match the
version in the root `Cargo.toml`. Download the asset, make it
executable and put it anywhere on your `PATH`:

```sh
chmod +x opengb-linux-x86_64
mv opengb-linux-x86_64 ~/.local/bin/opengb   # or /usr/local/bin, needs sudo
```

**From source** (needs rustc/cargo — 1.100.1 is what this repo is built
with; no toolchain pin):

```sh
git clone https://github.com/maestroi/QwenGB.git && cd QwenGB
cargo build --release
```

The binary lands in `target/release/opengb`. Confirm it:

```sh
./target/release/opengb --version
```

→ `opengb 0.2.0` (the version in the root `Cargo.toml`).

## Play

```sh
opengb roms/libbet.gb   # any .gb path you point it at
```

The 160×144 screen is drawn as real pixels when the terminal speaks one
of the graphics protocols `opengb` probes for — kitty graphics, sixel or
iTerm2 inline images — at a whole-number scale that fits the window.
Where the terminal supports none of them, the picture falls back to
half-block characters (two Game Boy rows per terminal row), also scaled
to fit and centred: 1:1 at ≥160 columns by 73 rows, smaller whole-number
scales below that (an 80×40 window draws an 80×72 GB-pixel picture).
Inside tmux the half-block picture is used, since tmux's pane is text
only. Only a terminal that cannot draw at all (no size, or under 1×2)
gives a one-line message, not a broken picture. A status line under the
screen shows the cartridge title and the keys (on the iTerm2 path the
picture is drawn on its own).

The game runs at the Game Boy's own speed (about 59.7 frames a second)
without drifting: if the terminal is slow to draw, drawn frames are
dropped and the game catches up, never slowed down — one minute of play
is one minute of game time.

**Keys:** arrow keys = Control Pad, `X` = A, `Z` = B, `Enter` = Start,
`Backspace` = Select, `p` = pause/resume (while paused the status line
says `PAUSED` and the picture stays on screen; game keys are ignored
until you resume), `Esc` or `q` quits and leaves the terminal as it was.
Buttons pressed together (A + a direction) work as on the real console.

**Battery saves:** on a cartridge whose type ends in `+BATTERY`, the
game's saved data (high scores, unlocked levels) is written to a `.sav`
file next to the ROM — `<ROM name>.sav`, the raw cartridge RAM byte for
byte, the same layout other emulators use — when you quit, and loaded
from it the next time you start that ROM. In `--headless` mode the
`.sav` is written when the run ends too. A missing `.sav` means a fresh
cartridge; a `.sav` of the wrong size gives a one-line warning and a
fresh cartridge, never a panic. Cartridges without a battery write no
`.sav`. (`.sav` files are git-ignored.)

## `--info`

```sh
opengb --info ROM
```

Prints the cartridge header — title, cartridge type by name, ROM and RAM
size, and whether the header checksum is valid — and exits 0. For
example, `opengb --info roms/tobu.gb` prints `title: TOBU` /
`type: MBC1+RAM+BATTERY` / `rom: 256 KiB`, and
`opengb --info test-roms/RenegadeRush.gb` prints `title: RENEGADERUSH` /
`type: MBC5+RAM+BATTERY` / `rom: 64 KiB`.

## Headless (for checks)

```sh
opengb --headless --frames N --screenshot out.png ROM
```

- `--headless` — run N frames without a terminal and save the final
  160×144 framebuffer as a grayscale PNG in the four GOAL shades
  (`#FFFFFF`/`#AAAAAA`/`#555555`/`#000000`).
- `--frames N` — frames to run (default 4096 — Blargg's test ROMs need
  it).
- `--serial` — print every byte the game sends to the serial port (link
  cable) to stdout.
- `--log FILE` — write one Gameboy Doctor line per executed
  instruction.
- `--dump-state PATH` — write a `key=value` state report (pc, halted,
  ime, lcdc, ly, stat, vram/oam occupancy, MBC1 bank) after the
  requested frames.
- `--input PATH` — headless only: apply `<frame> <0xMASK>` button-script
  lines (hex `BTN_*` mask, held until the next line) before the named
  frame.
- `--help` — print usage and exit. (`--help` lists the flags and the
  main keys; `p` for pause is shown in the in-game status line.)
- `--version` — print the version (the one in the root `Cargo.toml`)
  and exit.

A missing file, a file too small to be a cartridge, or a cartridge type
opengb does not support each prints one line on stderr and exits 1 —
never a panic. An unsupported type names the type, e.g.
`opengb: not a supported cartridge (…): Unsupported(8)`.

## Cartridge types

`ROM ONLY`, `MBC1`, `MBC3` and `MBC5` work, including the RAM and
battery variants — `--info` reports every type by name (e.g. `MBC3`,
`MBC5`, `MBC5+RAM+BATTERY`). One limit: the MBC3 clock (RTC) registers
hold what was written to them but are not emulated — they never tick.
MBC1, MBC3 and MBC5 banking is proven headless by Mooneye's
`emulator-only/mbc1/` and `emulator-only/mbc5/` suites, and the CPU,
timer and DMA timing by Blargg's `mem_timing` and Mooneye's acceptance
timer/DMA/interrupt tests.

The repo ships freely licensed ROMs under `roms/` (see
`roms/LICENSES.md`): `dmg-acid2.gb` (MIT), `libbet.gb` (zlib) and
`tobu.gb` (MIT + CC BY 4.0, *Tobu Tobu Girl*). Renegade Rush, the
Mooneye zip and Blargg's ROMs are downloaded at test time into the
git-ignored `test-roms/` folder from the URLs in `REFERENCES.md`, never
committed.

## Development

```sh
./verify.sh   # build + tests + clippy -D warnings + fmt check (the repo gate)
```

CI (`.github/workflows/ci.yml`) runs the same gate on `pull_request:`
and on `push:` to `main` only, plus the GOAL outcomes headless —
`cpu_instrs`, `instr_timing` and Blargg's `mem_timing` over serial, the
Mooneye MBC1/MBC5 and timer/DMA/interrupt suites (Mooneye zip
downloaded in CI from its REFERENCES.md URL), the dmg-acid2 screenshot
against `reference-dmg.png`, and `--info` on the three ROMs (test ROMs
downloaded in CI from their REFERENCES.md URLs). The release workflow
turns a pushed `v*` tag — which must match the version in the root
`Cargo.toml` — into a GitHub Release whose notes are that version's
section of `CHANGELOG.md`.
