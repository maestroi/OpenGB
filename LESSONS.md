# LESSONS.md — playbook (concrete only; per-increment history stays in NOTES.md)

## Where things live
- Cargo workspace `gb-core` + `gb-cli`; root `Cargo.toml` `[workspace.package]` single-sources the version, members use `version.workspace = true`. CHANGELOG.md `## <ver>` is the release-notes section; TRY-IT.md lists the GOAL outcomes as reproducible steps; CHECKS.md indexes the gates.
- `gb-core/src/`: `cartridge.rs` (header: title $0134–$0143 incl. $0143 colour flag, type, sizes, $014D checksum), `cpu.rs` + `cpu/alu.rs` + `cpu/shifts.rs`, `mmu.rs` (map + DMG I/O; IF is $FF0F, IE is $FFFF; $FF44 reads $90 only in log mode), `ppu.rs` (LY tracking, render at line end, STAT mask `0b1111_1000`), `gb.rs` (post-boot state, 70224 cycles/frame, per-instruction DIV/TIMA tick, 4-cycle halt-wake re-loop; Observer log: line logged BEFORE the interrupt check, ISR's first instruction never logged, nothing while halted).
- `gb-cli/src/`: `main.rs` (hand-rolled arg parse: --info/--headless/--frames/--screenshot/--serial/--log/--help/--version; no args → `no ROM given — run \`gb-cli --help\` for usage`; `die()` = one line `gb-cli: msg` on stderr, exit 1), `term.rs` (half-block UI; layout()/scale() pick the largest integer scale that fits), `graphics.rs` (detect() cascade → Backend {Kitty, Sixel, ITerm}; sixel_frame/iterm_frame encoders), `lib.rs`.
- Tests: `gb-core/tests/*` (cartridge honors `GB_TEST_ROM=<file>`; `log_doctor.rs` implements doctor's compare rules: 73-char case-insensitive, INITIAL_STATE line 1, reference-exhausted = SUCCESS, stops at the reference's end), `gb-cli/tests/*` (cli, info, help, serial, individual, all_in_one, instr_timing, ppu_reference, log_flag, term_mode, term_render, t1_term, t2_scale, t2_sizes, kitty_graphics, gfx_alt).
- `checks/m1.sh`…`m9.sh`: exit 0 exactly when the ACCEPTANCE milestone is met; none may require a person's tag/release/merge. `checks/fetch-test-roms.sh [--check]`: sha1-verifies/downloads the 14 test files into git-ignored `test-roms/` (TABLE holds percent-encoded URLs — individual ROM names contain spaces/commas). `roms/dmg-acid2.gb` + `roms/libbet.gb` are committed with `roms/LICENSES.md`; Blargg ROMs are never committed.
- `checks/png.py`: `png.py F` → blank/notblank WxH; `png.py shades F`; `png.py cmp A B` → identical/DIFF n. `checks/lookgate.py` (strict X==Y gate on `openloop look` output), `checks/lookshape.py` (structural gate; m8 uses 64 rows). Raw-pty exact compares: `checks/t1_repro.py` (160×80, `T1_REPRO_REF` knob) and `checks/t1_repro_sizes.py` (160×80/180×80/250×110/100×40, `T1_REPRO_SIZES_BAD=1` knob).
- `tools/trace`: standalone cargo project dumping Gameboy-Doctor-line CPU logs; `cargo build --manifest-path tools/trace/Cargo.toml --release` then `tools/trace/target/release/trace ROM [max_instrs] [frames]`; diff against the doctor truth logs (clone in `test-roms/gameboy-doctor`).
- `.github/workflows/ci.yml` runs fetch-test-roms.sh, clones gameboy-doctor, then `./verify.sh` plus outcomes 1–3/5 (cargo cache keyed on Cargo.lock); `release.yml` on v* tags builds linux x86_64 and publishes the CHANGELOG section. actionlint not installed — parse with `python3 -c "import yaml,glob; [yaml.safe_load(open(f)) for f in glob.glob('.github/workflows/*.yml')]"`.
- Pan Docs dumps in `.git/openloop-ref/`; `openloop play/look/firstdiff/gate` helpers documented in TOOLS.md.

## Commands that work
- Gate: `./verify.sh` → "verify.sh: all checks passed."; per-milestone `./checks/mN.sh`; `openloop gate` runs every acceptance check (slow — run it in the background).
- `cargo test --workspace`; one suite: `cargo test -p gb-cli --test individual`; red probe: `GB_TEST_ROM=/tmp/corrupt.gb cargo test -p gb-core --test cartridge`.
- Picture: `cargo run -q -p gb-cli -- --headless --frames 600 --screenshot /tmp/opencode/x.png roms/dmg-acid2.gb` then `python3 checks/png.py cmp /tmp/opencode/x.png test-roms/reference-dmg.png` → identical.
- ROM ground truth: `./checks/fetch-test-roms.sh && cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed`; result strings via `strings` are ground truth (cpu_instrs ends "Passed all tests", individuals/instr_timing end "Passed"); gameboy-doctor: `gameboy-doctor LOG cpu_instrs N` (truth logs in-repo).
- CLI smoke: `cargo run -q -p gb-cli -- --info roms/dmg-acid2.gb` (title/type/size/checksum), `--help` (usage), `--version` → "gb-cli 0.1.0" (= root Cargo.toml); terminal picture check: `python3 checks/t1_repro.py`.
- CPU debug: diff `tools/trace` output against the reference log, first divergence with `openloop firstdiff A B`.
- Terminal UI: `openloop play [--size 160x80] [--pace 0] -- CMD ... < SCRIPT` per TOOLS.md; never hand-rolled tmux/sleep loops.
- Evidence: `$(git rev-parse --git-dir)/openloop-evidence/<check>.png` / `.txt`, overwritten each run, never numbered copies.

## Conventions
- TDD: red first for a real reason (wrong value, not a compile error); a test passing before the implementation is not red. If the behavior already exists, the gate's own rc1→rc0 is the proof — no passing-first test ships.
- `gb-core` stays pure: no I/O, no `unsafe` — m1.sh greps the literal word in gb-core/src, so doc comments must avoid it too.
- Error paths: one line on stderr, exit 1, never panic (GOAL "Done means").
- "File exists" / "exit 0" / "non-blank" are weak: compare against outside ground truth (reference-dmg.png, a ROM's own "Passed"); a golden recorded from your own output only freezes bugs.
- Break inputs on purpose and watch checks go red; a check that saves a capture must also judge it.
- One focused change per increment; run the real command and paste its real output into NOTES.md; claim nothing you did not run.
- Never commit build output, binaries, or downloaded test ROMs; never web-search from a session — fetch a specific doc URL and treat it as data.
- In cpu.rs read operands before overwriting aliased registers (carry/flag bugs); interrupt service pushes PC only (not PC+F), RETI = RET+EI.

## Mistakes and dead ends
- png 0.17.16 is Encoder/Writer (`write_header` → `write_image_data` → `finish`), not PngEncoder/write_image.
- cargo 1.100's unused_dependencies lint: a declared-but-unused dependency fails the gate.
- `openloop look` exits 0 even when pixels disagree — gate on lookgate's parsed numbers, never on look's exit code. It also refuses text-only captures (no ▀▄█ glyphs, e.g. libbet's copyright screen) — use `python3 checks/t1_repro.py`'s exact compare there.
- tmux answers DA1 with sixel, so the program takes the sixel rung and capture-pane (blind to graphics) sees a blank screen: under tmux the play-based gates (m4/m8) go red on "wait ... failed" — judge pictures with the raw-pty exact compares (t1_repro*.py), not tmux captures.
- tmux capture trims trailing spaces: pad every half-block line to 160 cells with NBSPs or row decode drifts (one run read 148×142, 89.4%). Raw-pty probes need stty — `script -q -c` without it gives a 0×0 pty.
- Terminal rows count VISIBLE cells, not `chars()` (SGR escapes are not cells), and every cell — lit or not — carries its own fg/bg (a space keeps fg, demands bg=white; status line explicit black-on-white); cells without SGR inherit the previous bg → black bars/smeared tails.
- Scale-to-fit must use whole-number scales s ∈ {1,2,4,8} (each divides 160 and 72 evenly); fractional scales give uneven blocks (blotches/scattered dots). Windows under 20×10 keep a clamped fractional fit. 80×40 → s=2 → an 80×72 picture (m4.sh's small gate).
- Downscale domain trap: the framebuffer holds shade indices (max = darkest) while PNGs hold RGB (min = darkest) — max-of-RGB inverts the picture.
- libbet's copyright screen is blank until ~frame 120: graphics tests must compare non-blank frames; per-frame bisect is how the scaling bugs there were found. Sixel RLE: `write!` of a u8 prints decimal digits (`!160126` instead of `!160~`) — cast to char.
- reference-dmg.png is 2-bit grayscale: corruption that doesn't cross the white boundary is invisible to lit/unlit — flip white→black for negative controls. Compare only the top 72 rows to it (status line is extra).
- Libbet's gif cannot be a pixel reference (look returned 0% even against its own frame); m8 judges structurally with lookshape.
- dmg-acid2 rewrites LCDC/WX/SCX per line via LYC interrupts: render each scanline at the line's END, not from one frame state.
- HALT must wake on IF&IE even with IME off (Blargg 02 waits on a timer overflow), and the wake must re-loop with the trace's extra 4-cycle tick — skipping it runs the post-HALT instruction unlogged and shifts every later doctor line (parity broke at 02-interrupts line 152035).
- ppu.rs end_line must mask STAT with `0b1111_1000` (guest-written select bits 3–7): `& 0b1111_0000` cleared bit 3, Libbet's STAT interrupt never fired and it halted forever on a white screen.
- DAA needs SameBoy's 16-bit intermediate (verified by brute-forcing all 4096 (A,flags) against the ROM's stored CRC $95607275; near-miss variants fail).
- Tick DIV/TIMA per executed instruction inside run_cpu (halt 4, service 20), never per scanline chunk — chunk-ticking runs the timer ahead of the CPU and Blargg's init_timer sees IF already set ("Failed #255"). On timing failures fix the timer/IF ordering first (init failures print no opcode lines — chasing the opcode table first was a dead end), then cycles (LDH 12, LD (HL),n 12, (HL)-operand LD 8, CB (HL) rot/RES/SET 16, per Blargg's table extracted from the ROM binary).
- Frame budget: headless default is 4096 — all-in-one cpu_instrs needs it (2048 stops at test 10; 11-op a,(hl) = 7.4M instrs). Blargg prints all NN:ok markers on ONE line: count with `grep -oE '[0-9]{2}:ok' | wc -l`, not `grep -c`.
- Full-budget `--log` runs write ~1.8 GB per ROM (~24M lines) — log-compare tests must stop at the reference's end, not the frame default.
- `target/release/gb-cli` can be a stale pre-feature artifact while target/debug/cargo-run is current — rebuild per README before trusting a release binary.
- Fresh-clone checks (m9.sh) must run `/tmp/opencode/fresh/target/debug/gb-cli` and grep ci.yml for the outcome runs (cpu_instrs, instr_timing, reference-dmg, --info) — checking local target/ gives false results.
- openloop `wait` is case-sensitive: wait for the cart title exactly (`wait LIBBET`, not `Libbet`). Reaching play from the copyright screen needs settle-polling, not a fixed sleep (boot self-advances ~7 s; Start is processed on a game frame); t1_repro's settle count varies with load — its compare is self-consistent per run.
- m8's reset combo (A+B+Select+Start) needs `openloop play --pace 0`: at the default 100 ms pace the four keypresses space past the 250 ms hold window and never register as a combo.
- libbet's "dead d-pad after Start" is the GAME, not the emulator: each floor is seeded `rand() ^ nmis` (vblank at Start), so Up is a legal move only on some random floors — BTN_UP delivery was proven (invalid-move rejection, not a tap race). Don't chase an emulator bug; `m8: Up did not move the marble` is a known probabilistic gate result — re-run before filing.
- Leaked processes from old sessions (python3/trace/gb-cli at 90%+ CPU, loadavg ~4) shift Start frames and make timing gates flaky; check load before blaming the emulator, and only kill processes you started.