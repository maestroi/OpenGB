# roms/ — provenance and licences

Committed per GOAL.md ("ROMs: only freely licensed ones in `roms/`, with provenance
in `roms/LICENSES.md`"). Blargg's test ROMs and reference-dmg.png are NOT here: they
download at test time into the git-ignored `test-roms/` (see checks/fetch-test-roms.sh).

## dmg-acid2.gb
- Upstream: https://github.com/mattcurrie/dmg-acid2 (release v1.0 asset
  `dmg-acid2.gb`), Matt Currie.
- Licence: MIT — https://github.com/mattcurrie/dmg-acid2/blob/master/LICENSE
  (copyright Matt Currie; "the Software" provided as is, no warranty).
- sha1 e04b6f1b754fca299bea97fc54d00763a6f6b3ef (recorded in REFERENCES.md,
  verified 2026-12-17 on download).
- Used as: the PPU test ROM (M3/M4 picture reference runs).

## cgb-acid2.gbc
- Upstream: https://github.com/mattcurrie/cgb-acid2 (release v1.1 asset
  `cgb-acid2.gbc`), Matt Currie.
- Licence: MIT — https://raw.githubusercontent.com/mattcurrie/cgb-acid2/master/LICENSE
  (copyright Matt Currie; "the Software" provided as is, no warranty).
- sha1 c2514e74e80e10b5a6294ff49ece4ac58ca2ef0d (recorded in REFERENCES.md,
  verified 2026-12-24 on commit).
- Used as: the CGB boot + colour picture ground truth (M4a; its reference.png
  is fetched at check time, not committed, like reference-dmg.png).

## libbet.gb
- Upstream: https://github.com/pinobatch/libbet (release v0.08 asset `libbet.gb`),
  Damian Yerrick, "Libbet and the Magic Floor".
- Licence: zlib — https://github.com/pinobatch/libbet/blob/master/LICENSE
  (this software is provided in the hope that it will be useful, but without
  warranty; the zlib/libpng-style terms allow use and redistribution).
- sha1 bc173e97e0f9509051de84b33b0ce9ee3184e04e (recorded in REFERENCES.md,
  verified 2026-12-17 on download).
- Used as: the real game (M8 MVP, terminal play).

## tobu.gb
- Upstream: https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/tobu.gb,
  Tangram Games (Simon Larsen), "Tobu Tobu Girl".
- Licence: code MIT, graphics/text/music CC BY 4.0 —
  https://raw.githubusercontent.com/SimonLarsen/tobutobugirl/master/README.md
  and https://raw.githubusercontent.com/SimonLarsen/tobutobugirl/master/LICENSE
  (copyright Tangram Games).
- sha1 8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150 (recorded in REFERENCES.md,
  verified on download; re-fetched and `cmp`-identical to the committed file).
- Used as: the real game (M7, MBC1+RAM+BATTERY, 256 KB).
