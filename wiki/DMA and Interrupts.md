# DMA and Interrupts

M4b ground truth: Mooneye `acceptance/oam_dma/{basic,reg_read,sources-GS}`
and `acceptance/interrupts/{ie_push,if_ie_registers,intr_timing,
ei_sequence,ei_timing,di_timing-GS,halt_ime0_ei,halt_ime1_timing,
rapid_di_ei,div_timing,boot_regs-dmgABC}` pass headless via
`./checks/run-mooneye.sh` (14/14, verified in this increment).

- **verified** EI's effect is delayed one instruction: the instruction after
  EI runs before dispatch; a second EI while one is pending does not
  restart the delay (Mooneye `ei_sequence` asserts the handler's POP BC
  sees PC=$01A2, i.e. dispatch after the 2nd EI). DI disables immediately
  and cancels a pending EI (Pan Docs "Interrupts"; Mooneye
  `di_timing-GS`, `rapid_di_ei`).
- **verified** Interrupt dispatch is not atomic (Mooneye
  `interrupts/ie_push`): after the 2 wait M-cycles the PC high byte is
  pushed, then IE/IF are re-evaluated. If the high-byte write landed on
  $FFFF (IE) and cancelled every request, dispatch aborts with PC := old
  SP, no low-byte push, no IF ack; otherwise the (possibly
  re-prioritised) highest request is dispatched.
- **verified** IF reads with upper bits $E0 (Mooneye `if_ie_registers`:
  write $08 reads $E8, post-handler reads $E0, hardware-verified).
  Gameboy Doctor's reference-emulator truth reads IF raw ($00) at one
  line of 02-interrupts — a divergence of that emulator, not hardware;
  `--log` mode therefore reads IF raw, exactly as LY reads $90 there.
  IE reads raw ($B6 written reads $B6; `pushpop_af` ground truth, no M4b
  test asserts IE upper bits).
- **verified** OAM DMA copies one byte per M-cycle over 160 M-cycles;
  during a DMA the CPU reaches only HRAM and $FF46 (Pan Docs
  "OAM DMA Transfer", Mooneye `basic`, `reg_read`).
- **verified** DMA source decoding: $FE00–$FFFF reads the WRAM mirror
  ($FE00 → $DE00, $FF00 → $DF00), not OAM/IO — Mooneye `sources-GS`
  places its patterns at $DE00/$DF00 for exactly this and passes on DMG
  (gb-ctr describes the simplified external-bus decoding; the
  mirror behaviour is what the hardware-verified test pins).
- **verified** OAM reads/writes are blocked in PPU modes 2/3 and VRAM
  in mode 3 (Pan Docs "Accessing VRAM and OAM").
- **verified** CPU/PPU must stay phase-locked per CPU step: advancing the
  PPU by a chunk and then executing whole instructions let the CPU drift
  ahead by up to an instruction per chunk, and `di_timing-GS` (calibrated
  to a 4-cycle window at VBlank, `delay_long_time` 2505 ≈ one frame)
  failed until `gb.rs` interleaved per instruction.

Related: [[Timer]], [[Acceptance Checks]], [[Terminal Layout]].
