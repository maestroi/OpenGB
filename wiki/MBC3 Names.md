# MBC3 Names

- **verified** (Pan Docs "The Cartridge Header", `.git/openloop-ref/The_Cartridge_Header.html`): $0147 codes $0F/$10/$11/$12/$13 are `MBC3+TIMER+BATTERY`, `MBC3+TIMER+RAM+BATTERY`, `MBC3`, `MBC3+RAM`, `MBC3+RAM+BATTERY`.
- **verified** (our build, `cargo test -q -p opengb --test info_mbc3` → 5 passed): this project's names drop the TIMER wording and follow `checks/acceptance-m3.sh`: $0F and $13 → `MBC3+RAM+BATTERY`, $10 and $12 → `MBC3+RAM`, $11 → `MBC3`. `kind_of` accepts the whole range $0F–$13 (previously $10/$12 were `Unsupported`).
- **verified** (our build): headless `--headless --frames 60` runs of header-patched $0F/$10/$13 ROMs exit 0 with no panic; MBC3 banking itself is still M3b, not claimed here.

Related: [[MBC5 Names]], [[Acceptance Checks]].
