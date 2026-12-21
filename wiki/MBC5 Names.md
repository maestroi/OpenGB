# MBC5 Names

- **verified** (Pan Docs "The Cartridge Header", `.git/openloop-ref/The_Cartridge_Header.html`): $0147 codes $19–$1E are `MBC5`, `MBC5+RAM`, `MBC5+RAM+BATTERY`, `MBC5+RUMBLE`, `MBC5+RUMBLE+RAM`, `MBC5+RUMBLE+RAM+BATTERY`.
- **verified** (our build): `Cartridge::type_name()` returns those names and `--info` prints them; `cargo test -q -p opengb --test info_mbc5` → 6 passed. `CartKind::Mbc5` still covers all six codes for banking; the raw $0147 byte is kept only for the name.
- **theory**: MBC3 suffix naming ($0F/$10/$13) is left for M3a — its acceptance script anticipates a different scheme than Pan Docs' `MBC3+TIMER…` names; do not pre-empt it here.
