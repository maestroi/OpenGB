# Battery Saves

- **verified** (Pan Docs "The Cartridge Header", via GOAL.md): battery types are $0147 codes ending `+BATTERY` — $03 MBC1+RAM+BATTERY, $0F/$13 MBC3, $1B/$1E MBC5. RAM size from $0149: $02=8 KiB, $03=32 KiB, $04=128 KiB, $05=64 KiB.
- **verified** (our build): `Cartridge::has_battery()` matches exactly $03/$0F/$13/$1B/$1E; `Gb::load_cart_ram`/`cart_ram` (over `Mmu::set_cart_ram`/`cart_ram`) copy the whole RAM backing store byte-for-byte and reject wrong-size loads without touching RAM (`gb-core/tests/battery_ram.rs`, 3 passed).
- **verified** (our build): `opengb/src/battery.rs` is the only `.sav` I/O — `<ROM>.sav` beside the ROM, loaded at start (missing = fresh, wrong-size = one stderr warning + fresh, never panic), written at end of `--headless` and on terminal quit. Evidence: `./checks/acceptance-m5.sh` → `m5: ok`; `cargo test -q -p opengb --test battery_sav` → 3 passed (writer ROM's $42 at $A000 lands at `.sav` byte 0; a reader ROM serialises the saved $42 on restart).
- **ruled out**: loading a `.sav` by gating on file existence alone — a missing file must still produce a save target on exit, or first runs never save. `LoadedSave.initial: Option<Vec<u8>>` separates target from initial image.

Related: [[MBC3 Banking]], [[Acceptance Checks]], [[MBC5 Names]].
