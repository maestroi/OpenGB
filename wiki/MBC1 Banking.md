# MBC1 Banking

- **verified** (Pan Docs "MBC1"): the $4000–$5FFF secondary register supplies
  RAM-bank bits only on 32 KiB RAM carts and ROM upper bits only on 1 MiB+
  ROM carts; "In a smaller cartridge, some of the upper bits are ignored."
  Mode 0 locks $0000–$3FFF and $A000–$BFFF to bank 0; mode 1 ($6000–$7FFF)
  lets the secondary register bank both. 8 KiB RAM is a single bank, so in
  mode 1 the secondary register must not move $A000–$BFFF.
- **verified** (Mooneye `emulator-only/mbc1/ram_64kb.gb`, header type $03,
  ROM code $01 = 64 KiB, RAM code $02 = 8 KiB): the test zero-fills each
  RAM bank in mode 1, then selects $4000=$FC..$FF and expects the $A000/$B000
  pattern to read back. Before the fix our build sent serial `66` ×6; after
  gating the secondary register by physical RAM/ROM size it passes, as do
  all other MBC1 (except excluded `multicart_rom_8Mb`) and MBC5 ROMs
  (`./checks/acceptance-m2.sh` → `m2: ok`).
- **our build**: `gb-core/src/mmu.rs` `mbc1_ram_bank()` returns the
  secondary register only when mode 1 and `ram.len() > 0x2000`; the $4000
  ROM-bank upper bits apply only when `rom_banks() > 32`. Pinned by
  `gb-core/tests/mbc1_ram_bank.rs` (seen red: `left: 255, right: 66`).

Related: [[Acceptance Checks]], [[MBC5 Names]].
