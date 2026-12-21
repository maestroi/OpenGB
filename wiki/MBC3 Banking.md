# MBC3 Banking

- **verified** (Pan Docs "MBC3", `.git/openloop-ref/MBC3.html`): 7-bit ROM bank at $2000–$3FFF, writing $00 selects bank $01, banks $20/$40/$60 supported; $0000–$1FFF value $0A enables external RAM *and* RTC registers, $00 disables either; $4000–$5FFF selects RAM bank $00–$07 or RTC register $08–$0C at $A000–$BFFF; writing $00 then $01 to $6000–$7FFF latches the clock.
- **verified** (our build, `cargo test -q -p gb-core --test mbc3` → 8 passed): 7-bit masking (write $FF → $7F, $80 → $01), RAM enable gating, independent RAM banks, RTC values visible only after a $00→$01 latch, $01-alone and $01→$00 do not latch, RTC access requires RAM/Timer enable, selections above $0C map nothing (open bus), and `mmu.tick()` never changes a latched register.
- **theory** (our build's model, GOAL.md non-goal): the clock never ticks, so writes land in a live copy and reads see a copy taken at latch time; this matches the latch's purpose without a ticking source, but no hardware/Mooneye ROM pins it (no `emulator-only/mbc3/` in the Mooneye zip).
- **ruled out**: returning $00 for all $08–$0C selections (the M3a stub) — clock registers must hold what was written.

Related: [[MBC3 Names]], [[Acceptance Checks]], [[MBC1 Banking]].
