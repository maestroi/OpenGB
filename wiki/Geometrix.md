# Geometrix

AntonioND's puzzle game (GPL-3.0): rows/columns of 3+ matching shapes clear.
Related: [[CGB Colour]], [[MBC5 Names]], [[Acceptance Checks]].

## What is known (verified unless marked)

- **Header**: title `GEOMETRIX`, $0143=$80 (works on both → boots CGB on our
  console), $0147=$1B MBC5+RAM+BATTERY, 32 KB ROM, 8 KB RAM
  (**verified**: header bytes read from the fetched ROM, sha1
  634abc5f16ccc20696d428457dd3f9b7249c0942 per REFERENCES.md).
- **It boots and renders in colour** (**verified**: our build,
  `./checks/g3-m5.sh` — title at 300 frames, play after Start@30; both
  160x144 RGB PNGs read by Pillow; 5-bit palettes match the two upper
  pictures of its `screenshots.png`: title shared=22 with 1 ref-only colour,
  play shared=20 exact). The sheet is 660x596: four 320x288 (2x) pictures,
  upper two colour, lower two grey Game Boy (REFERENCES.md; confirmed by
  pixel sampling — lower quadrants are greenish-grey, upper are black-based
  colour).
- **Controls work** (**verified**: our build, headless `--input` diffs against
  the play screen: BTN_RIGHT moves the cursor 402 px, BTN_A (X) swaps 404 px,
  BTN_B (Z) rotates 258 px (0 px with the press removed — the leg fails if B
  breaks), BTN_START (Enter) shows the pause overlay 11776 px; readme: PAD
  move, A swap, B rotate, Start pause).
- **The title-screen halt is the game's, not a stuck CPU** (**verified**: our
  build + disassembly): no-input `--dump-state` gives `pc=007B halted=true`
  at every frame count — the game's own power-save loop; its code stub at
  $0078–$007A (`LD HL,$C7AE; LD (HL),0; HALT`) is reached from its interrupt
  handlers at $0040–$0060, and with Start applied the CPU runs game code
  (`pc=1D9C halted=false`, tools/disasm + `--dump-state`).
- **The reference screenshots were not shot with `(c<<3)|(c>>2)` expansion**
  (**theory** from pixel values: the sheet's 8-bit colours are pure `c<<3`
  truncation — 248/80 where our expansion gives 255/82 — so the check
  quantises both sides to 5 bits/channel and tolerates ≤2 missing reference
  colours; GOAL still pins our expansion, cgb-acid2 README).

## Ruled out

- "Geometrix needs an MBC5 gap": none — the existing `CartKind::Mbc5` covers
  $0147=$1B and the game runs (**verified**: our build, the check above).