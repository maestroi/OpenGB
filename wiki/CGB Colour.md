# CGB Colour

M4a (goal 3) landed: colour cartridges boot as CGB and render in colour.
Related: [[Save States]], [[Dmg Acid2]], [[Acceptance Checks]].

## What is known (verified unless marked)

- **cgb-acid2.gbc** ($0143=$C0, sha1 c2514e74e80e10b5a6294ff49ece4ac58ca2ef0d,
  Matt Currie, MIT) is the colour ground truth: its picture is static once
  drawn — 30 frames and 600 frames give the same screenshot, both
  pixel-identical to its reference.png (160x144) with the current build
  (**verified**: our build vs the fetched reference, `checks/png.py cmp`;
  the ROM's README says a line-based renderer suffices, and double speed /
  work-memory banks are not needed for it).
- **Which games are colour**: $0143 bit 7 ($80 works-on-both, $C0
  colour-only; bit 7 decides). Blargg's cpu_instrs.gb and the individual
  ROMs, and libbet.gb, all carry $80 — they boot CGB on our console
  (**verified**: header bytes read from the ROM files). cpu_instrs passes
  all 11 tests in CGB mode; libbet renders its white/black title
  (**verified**: our build — 2-colour PNG, same picture as the DMG build).
- **STOP is not HALT** (Pan Docs $FF4D): with the switch armed, STOP toggles
  double speed and the CPU stops 2050 M-cycles (DIV frozen), then execution
  resumes at the next instruction. The attempt's first cut set `halted`
  after STOP — the CPU never resumed and cpu_instrs stalled at its
  double-speed test (**verified**: firstdiff of --log, log ended at the
  STOP, 1.6M lines vs 29M; the fix made it pass, `gb-core/tests/cgb_stop.rs`).
- **Colour expansion**: `(c << 3) | (c >> 2)` per 5-bit channel, no other
  correction (cgb-acid2 README / GOAL) — `ppu::expand5` (**verified** against
  the README formula; the Pan Docs Palettes worked example matches).
- **State format is version 3** since M4a: VRAM/WRAM banks, CRAM, SPD, VDMA
  moment and the half-cycle PPU counter joined the payload (**verified**:
  `opengb/src/statefile.rs`; v2 files are refused as foreign versions).
- **Terminal colour is not landed**: the half-block/sixel/kitty paths still
  read the shade framebuffer (`frame`), which in CGB mode carries
  `shade_of(rgb)` — greyish, not the real colours (**theory**: to check when
  a [ux] colour-play item needs it; headless `--screenshot` is colour now).
- **M4b: interrupt_time passes at both speeds** — the ROM's shell buffers its
  console text in WRAM for its own `check_crc $C86CC74D` and never uses the
  serial port, so `--serial` prints 0 bytes; the pass is read back from the
  run's state file: four lines `00 00 00 / 00 08 0D / 01 00 00 / 01 08 0D`
  (the `01` column is the NR52 speed bit, read by the ROM — a minimal APU
  model, NR52 power/active bits/length counters, landed in M4b; the KEY1/STOP
  switch itself was M4a) + `Passed`, `cpu.a=0` = tests_passed
  (**verified**: our build, `checks/g3-m4b.sh`; the ROM's .s says "13 cycles
  at either speed").

## Ruled out

- "cpu_instrs stops passing because the CGB work is wrong": ruled out — the
  single cause was the STOP/halt bug; with it fixed the ROM passes in CGB
  mode with no other change (**verified**: `all_in_one` + direct run, all 11
  `NN:ok` + `Passed all tests`).