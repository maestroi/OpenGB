# Terminal Layout

- **verified** (ARCHITECTURE.md `term.rs`, GOAL.md "whole-number scale that
  fits the window", `checks/t1_repro_sizes.py`): the half-block picture uses
  the largest whole-number scale s ∈ {1,2,4,8} whose 160/s × 72/s picture fits
  cols × (rows−1), centred; each output pixel is the darkest shade of its
  source block. Windows under 20×10 keep the clamped fractional fit.
- **verified** (our build, `opengb/tests/layout_integer.rs`): 100×40 → 80×36
  s=2 off 10; 250×110 and 180×80 → 1:1 centred. A fractional+averaging
  layout (86×39 at 100×40) fails `checks/t1_repro_sizes.py` at 100×40 only.
- **verified** (Pan Docs STAT/mode timing, `gb-core/src/ppu.rs` sync_mode):
  STAT mode 0 (HBlank) and mode 2 fire mid-line; without mode-chunking in
  `Gb::step` Libbet never progresses past the white copyright screen (our
  build experiment). Libbet's fade-in therefore starts at f51 in headless
  frame counts; a white-boot static phase verified to f50, not f60.
