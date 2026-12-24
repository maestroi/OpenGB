# Mooneye Boot Regs

Why `misc/boot_regs-cgb` (goal 3 M4c's gate leg) cannot pass on this product
while the earlier goals' recorded checks stay green. Related:
[[CGB Colour]], [[DMA and Interrupts]], [[Acceptance Checks]].

## What is known

- **The two ROMs are hardware-indistinguishable but assert opposite boot
  registers** (**verified**: header bytes and assert immediates read from the
  ROM files; `checks/run-mooneye.sh` on the current build): both carry
  `$0143=0`, title `mooneye-gb `, mfg `test`, new licensee `ZZ`, old licensee
  `$33`, type/size/RAM `$00`, checksum `$2D` — identical headers.
  `acceptance/boot_regs-dmgABC.gb` asserts A=$01 F=$B0 B=$00 C=$13 D=$00
  E=$D8 H=$01 L=$4D (DMG console column); `misc/boot_regs-cgb.gb` asserts
  A=$11 F=$80 B=$00 C=$00 D=$00 E=$08 H=$00 L=$7C — exactly the
  "CGB (DMG mode)" column of Pan Docs *Power-Up Sequence* (the CGB boot ROM
  handing off a `$0143=0` cartridge in compatibility mode; B=$00 by the
  licensee rule, HL=$007C because B is not $43/$58).
- **Current build**: dmgABC PASSes (grey-mode boot values in `gb.rs` match
  its asserts), boot_regs-cgb FAILs with six `$42` (**verified**: our build,
  `./checks/run-mooneye.sh` both ROMs → `PASS … dmgABC`, `FAIL … boot_regs-cgb
  (serial bytes: 66 66 66 66 66 66)`, rc 1).
- **The trade-off is exact** (**verified**: scratch experiment on our build —
  grey-mode values set to the CGB-compat set, then reverted): with grey boot
  values A=$11 F=$80 B=$00 C=$00 D=$00 E=$08 H=$00 L=$7C, boot_regs-cgb
  prints `3 5 8 13 21 34` (pass) and boot_regs-dmgABC prints `66 66 66 66 66
  66` (fail). No third value set satisfies both; the ROMs differ only in
  their own code, which no product may key on.
- **Real hardware runs each on its own console** (**verified**: Pan Docs
  *Power-Up Sequence* register tables; the Mooneye suite ships dmgABC in
  `acceptance/` and the CGB-compat test in `misc/`). A DMG console leaves
  dmgABC's values, a CGB console leaves boot_regs-cgb's.

## Ruled out

- **"A console-model change lands M4c"** — ruled out by GOAL.md itself:
  "In grey mode the start values stay as they are now" (pins the DMG set that
  dmgABC asserts) and outcome 4 "all test ROMs of the earlier goals still
  pass" (dma-interrupts CHECKS bullet, DONE gate, runs dmgABC through the
  same flag-less `checks/run-mooneye.sh`). Any product behaviour that passes
  boot_regs-cgb for a `$0143=0` ROM breaks one of those two pins; a
  `--console`-style flag exists in no GOAL fact and no check passes one.
- **Header/licensee discrimination** — ruled out: headers identical (above).