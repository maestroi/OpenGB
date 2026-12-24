<!-- openloop:loop-tools -->
## OpenLoop's helpers (kept by the loop; do not edit this block)

- `/home/openloop/.local/bin/openloop play [--size 100x40] -- CMD ... < SCRIPT`: drives a terminal UI like a person (wait/expect text, type, key, screen FILE, ended); exits 0 when every step passes, else prints the failing step and the screen. Use it instead of hand-written tmux send-keys/sleep/capture-pane, also inside checks.
- `/home/openloop/.local/bin/openloop look SHOT [--before EARLIER] [--ref REFERENCE] -o OUT.png`: a screenshot side by side with an earlier one or a reference, changes in red, with a printed list of shapes and how far it agrees with the reference.
- `/home/openloop/.local/bin/openloop firstdiff A B [context-lines]`: the first line where two logs or traces differ, with context.
- `/home/openloop/.local/bin/openloop gate`: runs every acceptance check (CHECKS.md and each finished item's check) and lists each that fails; slow, so run it once in the background.
<!-- /openloop:loop-tools -->

## Repo toolchain (investigated 2026-12-17)

- Language/stack (GOAL.md): Rust, cargo workspace `gb-core` (no I/O) + `gb-cli`.
  No unsafe, no emulation crates; a PNG crate is fine for screenshots.
- Toolchain: rustc/cargo 1.100.1 (`~/.cargo/bin` on PATH). `cargo clippy` and
  `cargo fmt` are installed. No `rust-toolchain.toml` pin — rustup default is used.
- Build: `cargo build --workspace` (workspace does not exist yet — no Cargo.toml).
- Tests: `cargo test --workspace` (repo's own unit tests). Goal acceptance checks
  (Blargg ROMs, dmg-acid2 screenshot compare) are plan-item checks, never in verify.sh.
- Lint/format (cheap, in CI per GOAL.md): `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo fmt --all --check`.
- Run: `cargo run -p gb-cli -- [flags] ROM` once the workspace exists; CLI flags per GOAL.md
  (`--info`, `--headless --frames N --screenshot`, `--serial`, `--log`).
- Gate: `./verify.sh` — build + tests + clippy + fmt check, non-zero exit on any failure.
  With no Cargo.toml it prints "nothing to check" and exits 0 (empty-repo bootstrap).
- Gotchas:
  - Repo is currently empty (only GOAL.md / REFERENCES.md / TOOLS.md); the first
    increment creates the workspace and verify.sh starts checking for real.
  - `.gitignore` had no `target/`; added, so `cargo build` output never gets committed.
  - Network is up (crates.io reachable), so deps fetch fine. Test ROMs (Blargg,
    dmg-acid2, libbet) download at test time from the REFERENCES.md URLs into a
    git-ignored folder — never commit them (GOAL.md constraint).
  - No boot ROM: start from the post-boot DMG register state (GOAL.md "Facts").
  - Terminal UI needs 160×73 minimum; headless flags exist for checks.
- `tools/trace` (standalone cargo crate with its own `[workspace]`, debug aid): runs a ROM through gb-core's modules and prints Gameboy Doctor lines (LY forced $90; reference log order — the line is logged before the interrupt check, and an ISR's first instruction is not logged). Build: `cargo build --manifest-path tools/trace/Cargo.toml --release`; run: `tools/trace/target/release/trace ROM [max_instrs] [frames]`; compare with `openloop firstdiff OURS REF`.
- `tools/fix_retirements.py`: rewrites CHECKS.md retirement entries into the `openloop gate` form (`- **<exact plan name>** retired (superseded by `<one active check>`): <why>`); run once for the part-1 done-gate regression (2026-12-23).
- `tools/disasm/disasm.py` (M4a, standalone python3, no deps): minimal LR35902 linear disassembler for inspecting test ROMs — `python3 tools/disasm/disasm.py ROM START_HEX [LENGTH_HEX]` (image offsets) prints `ADDR: BYTES MNEMONIC`; data-only inspection aid, never part of the build.
- `tools/stateinfo/stateinfo.py` (goal-3 tool item, standalone python3, no deps, never part of the build): decodes OGBS save-state files — `python3 tools/stateinfo/stateinfo.py STATE [STATE2]` prints the header (OGBS magic, format version, payload length, FNV-1a checksum verdict) and the tagged payload fields (gb-core write_state order: cpu.*, mmu.*, cart.*, cgb.*, ppu.*, skip_log; blobs as length+sha1); with two files prints `identical` or the first differing field (`differ: name: v1 != v2`). Replaces the hand `python3 -` state/log decoding heredocs; tests in `tools/stateinfo/test_stateinfo.py`.
