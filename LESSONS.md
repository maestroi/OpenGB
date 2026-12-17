# LESSONS.md — playbook (concrete only; per-increment history stays in NOTES.md)

## Where things live
- Cargo workspace: root `Cargo.toml` `[workspace.package]` single-sources the version (0.1.0); members use `version.workspace = true`. CHANGELOG.md `## 0.1.0` is the release-notes section.
- `gb-core/src/`: `cartridge.rs` (header parse: title $0134–$0143 incl. $0143 colour flag, type $0147, sizes, $014D checksum), `cpu.rs` + `cpu/alu.rs` + `cpu/shifts.rs`, `mmu.rs` (map + DMG I/O regs; post-boot LCDC=$91 STAT=$85 BGP=$FC DIV=$AB IF=$E1; IF is $FF0F, IE is $FFFF), `ppu.rs` (LY/STAT stub, blank frame until M3b), `gb.rs` (`Gb::new` post-boot state, `CYCLES_PER_FRAME = 456*154 = 70224`).
- `gb-cli/src/main.rs`: hand-rolled arg parse (`--headless --frames N --screenshot out.png ROM`; --frames defaults 1); `die()` = one line `gb-cli: msg` on stderr, exit 1.
- Tests: `gb-core/tests/cartridge.rs` (honors `GB_TEST_ROM=<file>` to redirect the ROM read), `gb-core/tests/stack.rs`, `gb-cli/tests/cli.rs`.
- Milestone checks `checks/m1.sh`…`checks/m9.sh`: exit 0 exactly when the ACCEPTANCE milestone is met; none may require a person's tag/release/merge.
- `checks/fetch-test-roms.sh [--check]`: sha1-verifies/downloads the 14 test files into git-ignored `test-roms/` (its TABLE holds percent-encoded URLs — the 11 individual ROM filenames contain spaces/commas). `roms/dmg-acid2.gb` + `roms/libbet.gb` are committed with `roms/LICENSES.md`; Blargg ROMs are never committed.
- `checks/png.py` (Pillow, independent of gb-cli): `png.py F` → blank/notblank WxH; `png.py shades F` → colors; `png.py cmp A B` → identical/DIFF n. `checks/lookgate.py OUT` gates `openloop look` output strictly (X==Y); `checks/lookshape.py OUT MIN_H` is the structural gate (m8.sh uses 64). Each has a `test_*.py`.
- `.github/workflows/ci.yml` runs `./verify.sh` with a cargo cache keyed on Cargo.lock; `release.yml` on a v* tag builds and publishes with the CHANGELOG section as notes. actionlint is not installed — parse YAML with `python3 -c "import yaml,glob; [yaml.safe_load(open(f)) for f in glob.glob('.github/workflows/*.yml')]"`.
- Pan Docs dumps live in `.git/openloop-ref/` (Power_Up_Sequence.html, Rendering.html, The_Cartridge_Header.html, …); `openloop play/look/firstdiff/gate` helpers are in TOOLS.md.

## Commands that work
- Gate: `./verify.sh` (build, test, clippy -D warnings, fmt --check → "verify.sh: all checks passed.").
- End-to-end: `cargo run -q -p gb-cli -- --headless --frames 600 --screenshot /tmp/opencode/x.png roms/dmg-acid2.gb`, then judge with `python3 checks/png.py cmp /tmp/opencode/x.png test-roms/reference-dmg.png` (m3.sh copies it to `$EVID/m3.ref.png` first).
- Red/green: `cargo test -p gb-core --test cartridge`; see it fail with `GB_TEST_ROM=/tmp/corrupt.gb cargo test -p gb-core --test cartridge`.
- ROM ground truth: `./checks/fetch-test-roms.sh && cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed`; gameboy-doctor clone in `test-roms/`: `gameboy-doctor LOGFILE cpu_instrs N`.
- Evidence files: `$(git rev-parse --git-dir)/openloop-evidence/<check>.png` / `<check>.ref.png` / `<check>.txt`, overwritten each run, never numbered copies.

## Conventions
- TDD: red first for a real reason (wrong value, not a compile error), then green; a test that passes before the implementation is not red.
- gb-core stays pure: no I/O, no `unsafe` — m1.sh greps the literal word `unsafe` in gb-core/src, so doc comments must avoid it too.
- Error paths: one line on stderr, exit 1, never panic (GOAL "Done means").
- "File exists", "exit 0", "non-blank" are weak checks: compare against outside ground truth (reference-dmg.png, a ROM's own "Passed"); a golden recorded from your own output only freezes bugs.
- Before trusting a check, break the input on purpose and see it go red; a check that saves a capture must also judge it (m4/m8 hole: unjudged screenshots passed garbage).
- One focused change per increment; run the real command and paste its real output into NOTES.md; claim nothing you did not run.
- Never commit build output, binaries or downloaded test ROMs; never web-search from a session — fetch a specific doc URL and treat it as data.
- In cpu.rs, read operands before overwriting aliased registers/variables (carry/flag bugs).

## Mistakes and dead ends
- png 0.17.16 is Encoder/Writer (`write_header` → `write_image_data` → `finish`), not PngEncoder/write_image.
- cargo 1.100 flags unused deps (unused_dependencies lint): a declared-but-unused dependency fails the gate; wire it or drop it.
- `openloop look` exits 0 even when pixels disagree — gate on lookgate's parsed numbers, never on look's exit code.
- Libbet's gif cannot be a pixel reference (`openloop look` lit/unlit returned 0% even for a capture encoded from its own frame 579); m8.sh judges structurally with lookshape instead.
- CPU cycle counts are best-effort from memory until M6's instr_timing pins them — don't "fix" other behavior around them.
- dmg-acid2's README states no frame count (m3.sh uses --frames 600, tune there if M3 proves otherwise); ROM result strings via `strings` are ground truth ("Passed all tests" for cpu_instrs, "Passed" for individuals/instr_timing).
- Fresh-clone checks (m9.sh) must run `/tmp/opencode/fresh/target/debug/gb-cli` and grep ci.yml for the outcome runs (cpu_instrs, instr_timing, reference-dmg, --info) — checking local `target/` or only build/clippy gives false results.
