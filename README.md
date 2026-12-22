# OpenGB

A Game Boy (DMG — the original grey model) emulator you play in your
terminal, written from scratch in Rust: a cargo workspace with `gb-core`
(pure core, no I/O) and `opengb` (the frontend). See `GOAL.md` for the full
goal and `ARCHITECTURE.md` for the module map.

## Install

**From the Releases page:** once a `v*` tag is pushed, the release workflow
publishes a GitHub Release with a `opengb-linux-x86_64` binary. Download it,
make it executable and put it anywhere on your `PATH`:

```sh
chmod +x opengb-linux-x86_64
mv opengb-linux-x86_64 ~/.local/bin/opengb   # or /usr/local/bin, needs sudo
```

**From source** (needs rustc/cargo — 1.100.1 is what this repo is built
with; no toolchain pin):

```sh
git clone <this repo's URL> && cd opengb
cargo build --release
```

The binary lands in `target/release/opengb`.

## Play

```sh
opengb roms/libbet.gb   # any .gb path you point it at
```

The 160×144 screen is drawn with half-block characters (two Game Boy rows per
terminal row) and scales to your terminal window keeping the Game Boy's shape:
full-size 1:1 at ≥160 columns by 73 rows, scaled down below that (an 80×40
window draws an 80×72 GB-pixel picture). Only a terminal that cannot draw at
all (no size, or under 1×2) gives a one-line message, not a broken picture. A
status line under the screen shows the cartridge title and the keys. The game
runs at the Game Boy's own speed (about 59.7 frames a second).

**Keys:** arrow keys = Control Pad, `X` = A, `Z` = B, `Enter` = Start,
`Backspace` = Select, `p` = pause/resume (while paused the status line says
`PAUSED` and the picture stays on screen). Buttons pressed together (A + a
direction) work as on the real console. `Esc` or `q` quits and leaves the
terminal as it was.

**Battery saves:** on a cartridge whose type ends in `+BATTERY`, the saved
data is written to a `.sav` file next to the ROM — `<ROM name>.sav`, the raw
cartridge RAM byte for byte — when you quit (including `--headless` runs),
and loaded back on the next start. A missing `.sav` means a fresh cartridge;
a `.sav` of the wrong size gives a one-line warning and a fresh cartridge,
never a panic.

## `--info`

```sh
opengb --info ROM
```

Prints the cartridge header — title, cartridge type by name, ROM and RAM
size, and whether the header checksum is valid — and exits 0.

## Headless (for checks)

```sh
opengb --headless --frames N --screenshot out.png ROM
```

- `--headless` — run N frames without a terminal and save the final 160×144
  framebuffer as a grayscale PNG in the four GOAL shades
  (`#FFFFFF`/`#AAAAAA`/`#555555`/`#000000`).
- `--frames N` — frames to run (default 4096 — Blargg's test ROMs need it).
- `--serial` — print every byte the game sends to the serial port (link
  cable) to stdout.
- `--log FILE` — write one Gameboy Doctor line per executed instruction.
- `--version` — print the version (the one in the root `Cargo.toml`) and exit.

A missing file, a file too small to be a cartridge, or a cartridge type
opengb does not support each prints one line on stderr and exits 1 — never a
panic.

## Cartridge types

`ROM ONLY`, `MBC1`, `MBC3` and `MBC5` (RAM and battery variants) work —
banking is implemented for all three mappers, and `--info` reports every
type by name. One limit: the MBC3 clock (RTC) registers hold what was
written to them but are not emulated — they never tick. The repo ships
freely licensed ROMs under `roms/` (see `roms/LICENSES.md`):
`dmg-acid2.gb` (MIT), `libbet.gb` (zlib) and `tobu.gb` (MIT + CC BY 4.0).

## Development

```sh
./verify.sh   # build + tests + clippy -D warnings + fmt check (the repo gate)
```

CI (`.github/workflows/ci.yml`) runs the same gate on every push and pull
request plus the GOAL outcomes headless — `cpu_instrs`, `instr_timing` and
Blargg's `mem_timing` over serial, the Mooneye MBC1/MBC5 and
timer/DMA/interrupt suites (Mooneye zip downloaded in CI from its
REFERENCES.md URL), the dmg-acid2 screenshot against `reference-dmg.png`,
and `--info` on the three ROMs (test ROMs downloaded in CI from their
REFERENCES.md URLs); `.github/workflows/release.yml` turns a pushed `v*` tag —
which must match the version in the root `Cargo.toml` — into a GitHub Release
whose notes are that version's section of `CHANGELOG.md`.
