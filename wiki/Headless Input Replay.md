# Headless Input Replay

- **our build** (M7-move-prereq-1): `opengb --headless --input PATH` parses `<frame> <0xMASK>` lines with `parse_input_script` in `opengb/src/main.rs` and applies each mask via `Gb::mmu_mut().set_buttons` before the named frame (mask 0 before the first line, held until the next). Evidence: `cargo test -q -p opengb --test headless_input` → 5 passed; two Tobu 120-frame runs with `0 0x10` / `60 0x00` compare `identical` via `checks/png.py`.
- **verified** (Pan Docs "Joypad Input", via `gb-core/tests/joypad.rs`): $FF00 bit 4 = 0 selects the d-pad, pressed reads as 0, Right is bit 0 of the nibble — the synthetic ROM in `headless_input.rs` relies on this and its `--log` showed `A:2E` ($20 | $0E) with BTN_RIGHT set.
- **ruled out**: judging input replay by screenshot difference alone on an auto-scrolling game — frame drift differs even between identical runs (NOTES M7-move qa); the replay check is determinism (same script → identical), plus a synthetic-ROM effect check.
Related: [[Tobu Tobu Girl]], [[Acceptance Checks]]
