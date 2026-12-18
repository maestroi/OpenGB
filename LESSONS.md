# LESSONS.md — playbook (concrete only; per-increment history stays in NOTES.md)

## Where things live
- Cargo workspace `gb-core` + `gb-cli`; root `Cargo.toml` `[workspace.package]` single-sources the version, members use `version.workspace = true`. CHANGELOG.md `## <ver>` is the release-notes section.
- `gb-core/src/`: `cartridge.rs` (header: title $0134–$0143 incl. $0143 colour flag, type $0147, sizes, $014D checksum), `cpu.rs` + `cpu/alu.rs` + `cpu/shifts.rs`, `mmu.rs` (map + DMG I/O regs; IF is $FF0F, IE is $FFFF), `ppu.rs` (LY tracking, per-scanline render), `gb.rs` (post-boot state, 456*154 = 70224 cycles/frame).
- `gb-cli/src/`: `main.rs` (hand-rolled arg parse; `die()` = one line `gb-cli: msg` on stderr, exit 1), `term.rs` (terminal UI), `lib.rs`.
- Tests: `gb-core/tests/*` (cartridge honors `GB_TEST_ROM=<file>` to redirect the ROM read), `gb-cli/tests/*` (cli, info, serial, individual, ppu_reference, term_mode, term_render).
- `checks/m1.sh`…`m9.sh`: exit 0 exactly when the ACCEPTANCE milestone is met; none may require a person's tag/release/merge.
- `checks/fetch-test-roms.sh [--check]`: sha1-verifies/downloads the 14 test files into git-ignored `test-roms/` (TABLE holds percent-encoded URLs — individual ROM names contain spaces/commas). `roms/dmg-acid2.gb` + `roms/libbet.gb` are committed with `roms/LICENSES.md`; Blargg ROMs are never committed.
- `checks/png.py`: `png.py F` → blank/notblank WxH; `png.py shades F`; `png.py cmp A B` → identical/DIFF n. `checks/lookgate.py` (strict X==Y gate on `openloop look` output), `checks/lookshape.py` (structural gate; m8 uses 64 rows). Each has a `test_*.py`.
- `tools/trace`: separate cargo project dumping CPU instruction logs to diff against gameboy-doctor reference logs (clone in `test-roms/`).
- `.github/workflows/ci.yml` runs fetch-test-roms then `./verify.sh` (cargo cache keyed on Cargo.lock); `release.yml` on v* tags builds and publishes with the CHANGELOG section. actionlint not installed — parse with `python3 -c "import yaml,glob; [yaml.safe_load(open(f)) for f in glob.glob('.github/workflows/*.yml')]"`.
- Pan Docs dumps in `.git/openloop-ref/`; `openloop play/look/firstdiff/gate` helpers documented in TOOLS.md.

## Commands that work
- Gate: `./verify.sh` → "verify.sh: all checks passed."
- `cargo test --workspace`; one suite: `cargo test -p gb-cli --test individual`; red probe: `GB_TEST_ROM=/tmp/corrupt.gb cargo test -p gb-core --test cartridge`.
- Picture: `cargo run -q -p gb-cli -- --headless --frames 600 --screenshot /tmp/opencode/x.png roms/dmg-acid2.gb` then `python3 checks/png.py cmp /tmp/opencode/x.png test-roms/reference-dmg.png` → identical.
- ROM ground truth: `./checks/fetch-test-roms.sh && cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed`; gameboy-doctor: `gameboy-doctor LOG cpu_instrs N` (truth logs in-repo).
- CPU debug: `tools/trace` output vs reference log, first divergence with `openloop firstdiff A B`.
- Terminal UI: `openloop play [--size 160x80] -- CMD ... < SCRIPT` per TOOLS.md; never hand-rolled tmux/sleep loops.
- Evidence: `$(git rev-parse --git-dir)/openloop-evidence/<check>.png` / `.txt`, overwritten each run, never numbered copies.

## Conventions
- TDD: red first for a real reason (wrong value, not a compile error); a test passing before the implementation is not red.
- `gb-core` stays pure: no I/O, no `unsafe` — m1.sh greps the literal word in gb-core/src, so doc comments must avoid it too.
- Error paths: one line on stderr, exit 1, never panic (GOAL "Done means").
- "File exists" / "exit 0" / "non-blank" are weak: compare against outside ground truth (reference-dmg.png, a ROM's own "Passed"); a golden recorded from your own output only freezes bugs.
- Break inputs on purpose and watch checks go red; a check that saves a capture must also judge it.
- One focused change per increment; run the real command and paste its real output into NOTES.md; claim nothing you did not run.
- Never commit build output, binaries, or downloaded test ROMs; never web-search from a session — fetch a specific doc URL and treat it as data.
- In cpu.rs read operands before overwriting aliased registers (carry/flag bugs); interrupts push PC only (not PC+F), RETI = RET+EI.

## Mistakes and dead ends
- png 0.17.16 is Encoder/Writer (`write_header` → `write_image_data` → `finish`), not PngEncoder/write_image.
- cargo 1.100's unused_dependencies lint: a declared-but-unused dependency fails the gate.
- `openloop look` exits 0 even when pixels disagree — gate on lookgate's parsed numbers, never on look's exit code.
- tmux capture trims trailing spaces: pad every line to 160 cells with NBSPs or row decode drifts (one run read 148×142, 89.4%).
- reference-dmg.png is 2-bit grayscale: corruption that doesn't cross the white boundary is invisible to lit/unlit — flip white→black for negative controls. Compare only the top 72 rows to it (status line is extra).
- Libbet's gif cannot be a pixel reference (look returned 0% even against its own frame); m8 judges structurally with lookshape. libbet.gb still shows a white screen — M8a/M8 parked per DIRECTION.
- dmg-acid2 rewrites LCDC/WX/SCX per line via LYC interrupts: render each scanline at the line's END, not from one frame state.
- HALT must wake on IF&IE even with IME off (Blargg 02 waits on a timer overflow); interrupt service pushes PC only.
- DAA needs SameBoy's 16-bit intermediate (verified by brute force against the ROM's stored CRC $95607275; near-miss variants fail).
- Frame budget: headless default is 2048 (11-op a,(hl) = 7.4M instrs, 3.3s debug); all-in-one cpu_instrs stops at test 10 under 2048 frames — settle m5.sh's frame count before suspecting the CPU.
- `target/release/gb-cli` can be a stale pre-feature artifact while target/debug/cargo-run is current — rebuild per README before trusting a release binary.
- Fresh-clone checks (m9.sh) must run `/tmp/opencode/fresh/target/debug/gb-cli` and grep ci.yml for the outcome runs (cpu_instrs, instr_timing, reference-dmg, --info) — checking local target/ gives false results.
- CPU cycle counts are best-effort until M6's instr_timing pins them — don't "fix" other behavior around them.
- ROM result strings via `strings` are ground truth: "Passed all tests" for cpu_instrs, "Passed" for individuals/instr_timing.
