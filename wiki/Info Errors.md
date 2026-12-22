# Info Errors

`opengb --info` load errors, diagnosed in M9a-0 (our build, 2026-12-22; fixtures from `roms/dmg-acid2.gb`, output in `/tmp/opencode/m9a-diag/output.txt`):

- **verified (our build)**: missing file — rc=1, 1 line, `opengb: cannot read …/missing.gb: No such file or directory (os error 2)`, no panic.
- **verified (our build)**: 100-byte truncation — rc=1, 1 line, `…: TooSmall`, no panic.
- **verified (our build)**: byte `0x147` = `0x08` — rc=1, 1 line, `…: Unsupported(8)`, no panic.

Why, no divergence: **theory → verified by reading code + run**: `opengb/src/main.rs:256-259` sends both `fs::read` failure and `Cartridge::load` error through one `die()` (single `eprintln!`, `exit(1)`) before the `--info` branch; `gb-core/src/cartridge.rs:106-109` returns `TooSmall` below `HEADER_MIN` (`0x0150`) and `Unsupported(bytes[0x147])` when `kind_of` rejects the code. So M9a-1/2/3 need no fix on this evidence.

Related: [[Acceptance Checks]]
