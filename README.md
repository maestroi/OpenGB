# gb-cli

A Game Boy (DMG — the original grey model) emulator you play in your
terminal, written from scratch in Rust: a cargo workspace with `gb-core`
(pure core, no I/O) and `gb-cli` (the frontend). See `GOAL.md` for the full
goal and `ARCHITECTURE.md` for the module map.

## Install

**From the Releases page:** once a `v*` tag is pushed, the release workflow
publishes a GitHub Release with a `gb-cli-linux-x86_64` binary. Download it,
make it executable and put it anywhere on your `PATH`:

```sh
chmod +x gb-cli-linux-x86_64
mv gb-cli-linux-x86_64 ~/.local/bin/gb-cli   # or /usr/local/bin, needs sudo
```

**From source** (needs rustc/cargo — 1.100.1 is what this repo is built
with; no toolchain pin):

```sh
git clone <this repo's URL> && cd gb-cli
cargo build --release
```

The binary lands in `target/release/gb-cli`.

## Run

Headless mode is what works today — terminal mode arrives at M4 and
`--info` at M2, so for now every run needs `--headless`:

```sh
gb-cli --headless --frames 60 --screenshot out.png roms/dmg-acid2.gb
```

- `--headless` — required for now; without it gb-cli exits 1 with one line
  saying terminal mode arrives at M4.
- `--frames N` — run N frames (default 1) at the Game Boy's own cycle rate.
- `--screenshot PATH` — save the final 160×144 framebuffer as a grayscale
  PNG in the four GOAL shades (`#FFFFFF`/`#AAAAAA`/`#555555`/`#000000`).
- The ROM is any path you point it at. The repo ships two freely licensed
  ones under `roms/` (see `roms/LICENSES.md`): `dmg-acid2.gb` and
  `libbet.gb`.

A missing file, a file too small to be a cartridge, or a cartridge type
gb-cli does not support each prints one line on stderr and exits 1 — never a
panic.

## Development

```sh
./verify.sh   # build + tests + clippy -D warnings + fmt check (the repo gate)
```

CI (`.github/workflows/ci.yml`) runs the same gate on every push and pull
request; `.github/workflows/release.yml` turns a pushed `v*` tag — which
must match the version in the root `Cargo.toml` — into a GitHub Release
whose notes are that version's section of `CHANGELOG.md`.
