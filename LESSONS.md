# LESSONS.md — playbook (concrete only; per-increment history stays in NOTES.md)

## Where things live
- Cargo workspace `gb-core` + `gb-cli`; root `Cargo.toml` `[workspace.package]` single-sources the version (members `version.workspace = true`). CHANGELOG.md `## <ver>` = release notes; TRY-IT.md = GOAL outcomes as steps; CHECKS.md indexes gates; TOOLS.md = openloop helpers; ARCHITECTURE.md = module boundaries; wiki/Terminal Graphics.md = terminal-protocol notes.
- `gb-core/src/`: `cartridge.rs` (header: title $0134–$0143 incl. $0143 colour flag, type, sizes, $014D checksum), `cpu.rs` + `cpu/alu.rs` + `cpu/shifts.rs`, `mmu.rs` (IF $FF0F, IE $FFFF; $FF44 reads $90 only in log mode), `ppu.rs` (LY tracking, render at line end, STAT mask `0b1111_1000`), `gb.rs` (post-boot state, 70224 cycles/frame, per-instruction DIV/TIMA tick, 4-cycle halt-wake re-loop; Observer log: line logged BEFORE interrupt check, ISR's first instruction never logged, nothing while halted).
- `gb-cli/src/`: `main.rs` (hand-rolled parse: --info/--headless/--frames/--screenshot/--serial/--log/--help/--version; `die()` = one line `gb-cli: msg` on stderr, exit 1), `term.rs` (half-block UI; layout()/scale() integer scales; play_kitty/play_sixel/play_iterm), `graphics.rs` (detect() cascade: TMUX set → None, then kitty APC probe, DA1 level-4 sixel, OSC 1337 iTerm; apc_delete() before every put), `lib.rs`.
- Tests: `gb-core/tests/*` (cartridge honors `GB_TEST_ROM`; log_doctor = doctor's compare rules: 73-char case-insensitive, INITIAL_STATE line 1, reference-exhausted = SUCCESS, stops at the reference's end); `gb-cli/tests/*` (cli, info, help, serial, individual, all_in_one, instr_timing, ppu_reference, log_flag, term_mode, term_render, t1_term, t2_scale, t2_sizes, kitty_graphics, gfx_alt, tmux_fallback, t4_kitty).
- `checks/m1.sh`…`m9.sh` exit 0 exactly when the milestone is met; none may require a person's tag/release/merge. `checks/fetch-test-roms.sh [--check]` sha1-verifies 14 test files into git-ignored `test-roms/` (TABLE holds percent-encoded URLs — individual names contain spaces/commas). `roms/dmg-acid2.gb` + `roms/libbet.gb` committed with `roms/LICENSES.md`; Blargg ROMs never committed.
- `checks/png.py`: `png.py F` → blank/notblank WxH; `shades F`; `cmp A B` → identical/DIFF n. `lookgate.py` strict X==Y gate on `openloop look`; `lookshape.py` structural (m8: 64 rows). Raw-pty exact compares: `t1_repro.py` (160×80, `T1_REPRO_REF`), `t1_repro_sizes.py` (4 sizes, `T1_REPRO_SIZES_BAD=1`), `t1_ux.py`; kitty probe-pty helper `t4_kitty_pty.py`.
- `tools/trace`: `cargo build --manifest-path tools/trace/Cargo.toml --release`, then `trace ROM [max_instrs] [frames]`; diff vs doctor truth logs (clone in `test-roms/gameboy-doctor`).
- `.github/workflows/ci.yml`: fetch ROMs, clone gameboy-doctor, `./verify.sh`, outcomes 1–3/5 (cargo cache keyed on Cargo.lock); `release.yml` on v* tags builds linux x86_64 + publishes the CHANGELOG section. actionlint absent — parse with `python3 -c "import yaml,glob; [yaml.safe_load(open(f)) for f in glob.glob('.github/workflows/*.yml')]"`.
- Pan Docs dumps in `.git/openloop-ref/`; openloop play/look/firstdiff/gate documented in TOOLS.md.

## Commands that work
- Gate: `./verify.sh` → "verify.sh: all checks passed."; per-milestone `./checks/mN.sh`; `openloop gate` runs every acceptance check (slow — run it in the background).
- `cargo test --workspace`; one suite: `cargo test -p gb-cli --test individual`; red probe: `GB_TEST_ROM=/tmp/corrupt.gb cargo test -p gb-core --test cartridge`.
- Picture: `cargo run -q -p gb-cli -- --headless --frames 600 --screenshot /tmp/opencode/x.png roms/dmg-acid2.gb` then `python3 checks/png.py cmp /tmp/opencode/x.png test-roms/reference-dmg.png` → identical.
- ROM ground truth: `./checks/fetch-test-roms.sh && cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed`; `strings` of ROMs is ground truth (cpu_instrs ends "Passed all tests"; individuals/instr_timing end "Passed"); doctor: `gameboy-doctor LOG cpu_instrs N`.
- CLI smoke: `--info roms/dmg-acid2.gb`, `--help`, `--version` → "gb-cli 0.1.0" (= root Cargo.toml); terminal picture: `python3 checks/t1_repro.py` and `t1_repro_sizes.py`.
- CPU debug: diff `tools/trace` output against the reference log; first divergence with `openloop firstdiff A B`.
- Terminal UI: `openloop play [--size 160x80] [--pace 0] -- CMD ... < SCRIPT` per TOOLS.md; never hand-rolled tmux/sleep loops.
- Evidence: `$(git rev-parse --git-dir)/openloop-evidence/<check>.png` / `.txt`, overwritten each run, never numbered copies.

## Conventions
- TDD: red first for a real reason (wrong value, not a compile error); a test passing before the implementation is not red. If the behavior already exists, the gate's own rc1→rc0 is the proof — no passing-first test ships.
- New check files must be committed with plain git in the same increment as their NOTES block: the loop's auto-commit keeps only NOTES.md/PLAN.md and its resets orphan every other write (checks/t4_ux.py orphaned 23×); recover an orphan with `git show <orphan-sha>:checks/<file>.py`.
- `gb-core` stays pure: no I/O, no `unsafe` — m1.sh greps the literal word in gb-core/src, so doc comments must avoid it too.
- Error paths: one line on stderr, exit 1, never panic (GOAL "Done means").
- "File exists" / "exit 0" / "non-blank" are weak: compare against outside ground truth (reference-dmg.png, a ROM's own "Passed", a fresh headless screenshot); a golden recorded from your own output only freezes bugs.
- Break inputs on purpose and watch checks go red; a check that saves a capture must also judge it.
- One focused change per increment; run the real command and paste its real output into NOTES.md; claim nothing you did not run.
- Never commit build output, binaries, or downloaded test ROMs; never web-search from a session — fetch a specific doc URL and treat it as data.
- In cpu.rs read operands before overwriting aliased registers (carry/flag bugs); interrupt service pushes PC only (not PC+F), RETI = RET+EI.

## Mistakes and dead ends
- png 0.17.16 is Encoder/Writer (`write_header` → `write_image_data` → `finish`), not PngEncoder/write_image.
- cargo 1.100's unused_dependencies lint: a declared-but-unused dependency fails the gate.
- `openloop look` exits 0 even when pixels disagree — gate on lookgate's parsed numbers, never look's exit code; it also refuses text-only captures (no ▀▄█ glyphs, e.g. libbet's copyright screen) — use t1_repro's exact compare there.
- tmux 3.4 answers DA1 with sixel level 4, so detect() once took the sixel rung under tmux and capture-pane (graphics-blind) saw blanks, reddening every play gate; fixed by detect() → None when TMUX is set (tmux_fallback.rs). tmux capture also trims trailing spaces: pad half-block lines to 160 cells with NBSPs. Raw-pty probes need stty — `script -q -c` without it gives a 0×0 pty.
- Terminal rows count VISIBLE cells, not `chars()` (SGR escapes are not cells), and every cell — lit or not — carries its own fg/bg (unlit cells emitting no SGR inherit the previous bg → black bars/smeared tails; status line needs explicit black-on-white).
- Scale-to-fit must use whole scales s ∈ {1,2,4,8} (each divides 160 and 72 evenly); fractional scales give uneven blocks (blotches/scattered dots); windows under 20×10 keep a clamped fractional fit; 80×40 → s=2 → 80×72 picture. Resize keeps the startup picture size (480×432) instead of refitting — known, routed to M4.
- Downscale domain trap: framebuffer holds shade indices (max = darkest) while PNGs hold RGB (min = darkest) — max-of-RGB inverts the picture.
- libbet's copyright screen is blank until ~frame 120: graphics tests must compare non-blank frames; per-frame bisect found the scaling bugs. Sixel RLE: `write!` of a u8 prints decimal digits (`!160126` not `!160~`) — cast to char.
- reference-dmg.png is 2-bit grayscale: corruption not crossing the white boundary is invisible to lit/unlit — flip white→black for negative controls; compare only the top 72 rows (status line is extra).
- Libbet's gif cannot be a pixel reference (look returned 0% even against its own frame); m8 judges structurally with lookshape.
- dmg-acid2 rewrites LCDC/WX/SCX per line via LYC interrupts: render each scanline at the line's END, not from one frame state.
- HALT must wake on IF&IE even with IME off (Blargg 02 waits on a timer overflow), and the wake must re-loop with the trace's extra 4-cycle tick — skipping it runs the post-HALT instruction unlogged and shifts every later doctor line.
- ppu.rs end_line must mask STAT with `0b1111_1000` (guest-written select bits 3–7): `& 0b1111_0000` cleared bit 3, Libbet's STAT interrupt never fired and it halted forever on a white screen.
- DAA needs SameBoy's 16-bit intermediate (verified by brute-forcing all 4096 (A,flags) against the ROM's stored CRC $95607275; near-miss variants fail).
- Tick DIV/TIMA per executed instruction inside run_cpu (halt 4, service 20), never per scanline chunk — chunk-ticking runs the timer ahead and Blargg's init_timer sees IF already set ("Failed #255"). On timing failures fix timer/IF ordering first (init failures print no opcode lines), then cycles (LDH 12, LD (HL),n 12, (HL)-operand LD 8, CB (HL) rot/RES/SET 16, per Blargg's table).
- Frame budget: headless default 4096 — all-in-one cpu_instrs needs it (2048 stops at test 10; 11-op a,(hl) = 7.4M instrs). Blargg prints all NN:ok markers on ONE line: count with `grep -oE '[0-9]{2}:ok' | wc -l`, not `grep -c`.
- Full-budget `--log` runs write ~1.8 GB per ROM (~24M lines) — log-compare tests must stop at the reference's end, not the frame default.
- kitty strobe: every put must be preceded by exactly one apc_delete (`\x1b_Ga=d,d=i,i=1`); the delete APC carries no `;`, so parsers must find the APC's ST first, then split ctrl/payload at the first `;` inside.
- `target/release/gb-cli` can be a stale pre-feature artifact while target/debug/cargo-run is current — rebuild per README before trusting a release binary.
- Fresh-clone checks (m9.sh) must run `/tmp/opencode/fresh/target/debug/gb-cli` and grep ci.yml for the outcome runs (cpu_instrs, instr_timing, reference-dmg, --info) — checking local target/ gives false results.
- openloop `wait` is case-sensitive: wait for the cart title exactly (`wait LIBBET`). Reaching play from the copyright screen needs settle-polling, not a fixed sleep (boot self-advances ~7 s; Start is processed on a game frame); settle counts vary with load — compares are self-consistent per run.
- m8's reset combo (A+B+Select+Start) needs `openloop play --pace 0`: at the default 100 ms pace the four keypresses space past the 250 ms hold window and never register as a combo.
- libbet's "dead d-pad after Start" is the GAME, not the emulator: each floor is seeded `rand() ^ nmis` (RANDOMIZE_SEED=1), so Up is a legal move only on some random floors; keys are delivered (BTN_UP proven on a dead run, rejected as an invalid move). m8.sh presses Up then the other arrows and requires some roll capture to differ from rest. The debug build lags real-time pacing under load and its phase seeds the same bad floor run after run.
- Leaked processes from old sessions (python3/trace/gb-cli at 90%+ CPU, loadavg ~4) shift Start frames and make timing gates flaky; check load before blaming the emulator, and only kill processes you started. Startup "terminal size unknown — run gb-cli in a terminal" is the same load flake (size probe fails under the harness pane); the raw-pty path runs fine.
