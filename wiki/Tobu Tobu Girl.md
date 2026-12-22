# Tobu Tobu Girl

- **verified** (REFERENCES.md / gbdev/database, re-fetched 2026-12-22): `roms/tobu.gb` sha1 `8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150`, 256 KB, Tangram Games (Simon Larsen, 2017). Code MIT, graphics/text/music CC BY 4.0 — credited in `roms/LICENSES.md`.
- **verified** (our build, `opengb --info roms/tobu.gb`): `title: TOBU`, `type: MBC1+RAM+BATTERY`, `rom: 256 KiB`, `ram: 8 KiB`, `checksum: ok` — header type byte $03, RAM size code $02. MBC1 naming $01/$02/$03 → `MBC1`/`MBC1+RAM`/`MBC1+RAM+BATTERY` (Pan Docs $0147) landed in M7a (`opengb/tests/info_tobu.rs`); the ROM itself was already committed in an earlier commit.
- **theory**: title screen / playability (M7b/M7) — not yet checked in this increment.
- **our build**: M7b-2a `--dump-state` at 600 frames on `roms/tobu.gb` printed `pc=006B halted=false ime=false lcdc=C0 ly=07 stat=02 vram_nonzero=0 oam_nonzero=0 rom_bank=0001 rom_bank_hi=00 mode1=false` — this only verifies what our build reports, not how the target behaves; first-failing-stage classification is M7b-2b's work, not claimed here.
