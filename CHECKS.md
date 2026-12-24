# CHECKS.md — ground-truth checks that run today (exit 0 = pass)

Checks for the milestone scripts (`checks/m1.sh … m9.sh`) are not listed here:
each proves its ACCEPTANCE milestone and only passes once that milestone's code
exists (see PLAN.md). The two below run today and can fail:

- **opengb-rename** (M1a): `cargo test -q -p opengb --test opengb_name` — binary located by walking up from the test executable (no CARGO_BIN_EXE_*), asserting `--version` starts `opengb ` with the manifest version, `--help` usage is `opengb`, and the no-args / unknown-flag errors are `opengb:`-prefixed with no `gb-cli` anywhere; seen red pre-rename (2 failures: no `opengb` binary found) and green after. The headless leg is the PLAN M1a check itself (release build + `--version` + 3-frame dmg-acid2 screenshot read back by Pillow at 160×144).
- **test-roms** (M3/M5–M7): `./checks/fetch-test-roms.sh --check`
  (sha1-verifies the 14 downloaded ROMs/references against REFERENCES.md and the
  recorded hashes; fails on a missing file or mismatch — seen red on a corrupted
  `instr_timing.gb`)
- **png-helper** (M3): `python3 checks/test_png.py`
  (checks/png.py read back with exact expected values from Pillow-built images;
  seen red against a stub that printed "blank" for everything)
- **png-down2** (M8): `python3 checks/test_png.py` — down2 cases: `checks/png.py down2` halves a 2x-upscaled reference (every 2x2 block uniform, DMG palette mapped to nearest 0/85/170/255 shade); seen red before the mode existed (rc 2) and on a non-uniform block / odd size (rc 1, no output). The real reference leg: `python3 checks/png.py down2 /tmp/opencode/renegade-title.png /tmp/opencode/renegade-title-160.png && python3 checks/png.py cmp /tmp/opencode/ren-600.png /tmp/opencode/renegade-title-160.png` printed `identical` (rc 0) against a 600-frame gb-cli screenshot, and `DIFF 1 pixel` (rc 1) after flipping one pixel of the downscaled reference
- **png-grey** (M7): `python3 checks/test_png.py` — grey cases: `checks/png.py grey` rewrites a reference 1:1 as "L", each DMG-palette colour mapped to the nearest 0/85/170/255 shade (screenshot1.bmp is 160x144 RGB, the headless screenshot is grayscale); seen red before the mode existed (rc 2). The real reference leg: `python3 checks/png.py grey /tmp/opencode/tobu-ref.bmp /tmp/opencode/tobu-grey2.png` then `png.py cmp` against an independently computed mapping printed `identical` (rc 0); acceptance-m7 greys the reference before its `png.py cmp`, so it is red today only because the current build draws Tobu all-white (M7b), not on the mapping.
- **pacing** (M6): `cargo test -q -p opengb --test pacing` — `catch_up_frames` (ahead: 0 steps; on schedule: 1; 32 ms late at 16 ms/frame: 3 steps; 50 ms slow draw: 4 steps, next deadline +14 ms; 160 ms stall: 11 steps — game time never dropped, only drawn frames) plus `schedule_next` for the paused repaint only (behind resyncs, game time frozen) and `hold_expired` (a tap is sampled for at least `MIN_HOLD_FRAMES` frames however slow a redraw is, plus `HOLD`); seen red: unresolved `catch_up_frames` import before the helper landed, and earlier 2 hold tests failed on the wall-clock-only expiry before the frame floor landed.
- **check-gates** (M4/M8): `python3 checks/test_lookgate.py && python3 checks/test_lookshape.py`
  (the gates m4.sh/m8.sh judge terminal captures with, against real `openloop
  look` output lines; seen red against stubs that exit 0 for everything — the
  one-pixel-off and blank-capture cases fail for real)
- **cartridge-header** (M2): `cargo test -p gb-core --test cartridge`
  (real committed ROMs roms/dmg-acid2.gb + roms/libbet.gb against title/type/
  sizes/checksum values dumped independently, plus synthetic headers with the
  documented $014D checksum; seen red against the stub — 5 failures, e.g.
  `left: TooSmall, right: Unsupported(5)` — and against a corrupted acid2 copy
  via GB_TEST_ROM — 2 failures)
- **stack-end-to-end** (M3a): `cargo run -q -p opengb -- --headless --frames
  3 --screenshot /tmp/opencode/m3a.png roms/dmg-acid2.gb && python3 -c "from
  PIL import Image; im = Image.open('/tmp/opencode/m3a.png'); assert im.size
  == (160, 144), im.size; print(im.size)"` (drives the wired stack over a real
  ROM; the PNG is read back by independent Pillow at exact 160×144 — seen red
  on a truncated ROM, CLI exits 1 "TooSmall", and on a 16×16 PNG, the assert
  fails; the picture is blank until M3b, which is allowed at M3a)
- **cli-info** (M2): `cargo test -p opengb --test info` (real binary `--info` on
  the committed ROMs against header values dumped independently — DMG-ACID2 /
  ROM ONLY / 32 KiB, LIBBET ($0143 colour flag) / ROM ONLY, CPU_INSTRS / MBC1 /
  64 KiB when fetched — plus missing / too-small / unsupported-type inputs that
  must print one line and exit 1, never panic; seen red on the pre-M2 binary
  ("unknown flag --info", 3 failures) and on a deliberately wrong type name
  "ROM-ONLY" (2 failures))
- **info-mbc5** (M2a): `cargo test -q -p opengb --test info_mbc5` — real binary
  `--info` on synthetic headers patched into roms/dmg-acid2.gb (checksum
  recomputed) asserting the full five-line output for every MBC5 $0147 code
  $19/$1A/$1B/$1C/$1D/$1E against Pan Docs names (MBC5, MBC5+RAM,
  MBC5+RAM+BATTERY, MBC5+RUMBLE, MBC5+RUMBLE+RAM, MBC5+RUMBLE+RAM+BATTERY);
  seen red before the change (6 failures: bare `MBC5` for $19–$1B,
  `Unsupported(28/29/30)` for $1C–$1E) and green after (6 passed)
- **info-mbc3** (M3a): `cargo test -q -p opengb --test info_mbc3` — real binary
  `--info` on synthetic headers patched into roms/dmg-acid2.gb (checksum
  recomputed) asserting the full five-line output for MBC3 $0147 codes
  $0F/$13 `MBC3+RAM+BATTERY`, $10/$12 `MBC3+RAM`, $11 `MBC3` (acceptance-m3
  names, TIMER wording dropped), plus a `--headless --frames 60` run of
  $0F/$10/$13 ROMs exiting 0 with no panic; seen red before the change
  (5 failures: bare `MBC3`, `Unsupported(16)` for $10, `Unsupported(18)`
  for $12) and green after (5 passed)
- **mbc3-banking** (M3b): `cargo test -q -p gb-core --test mbc3` — synthetic 2 MiB ROM / 32 KiB RAM MBC3 cart via the Mmu API: 7-bit ROM bank (0→1, $FF→$7F), RAM enable gating, independent RAM banks, RTC $08–$0C visible only after a $00→$01 latch ($01-alone and $01→$00 do not latch, RAM/Timer enable required), $0D maps nothing, and latched values unchanged after `tick(1_000_000)`; seen red before the change (4 failures: RTC reads returned 0, $0D returned 0) and green after (8 passed)
- **timer** (M4a): `./checks/run-mooneye.sh test-roms/mooneye/acceptance/timer/*.gb` — all 13 Mooneye acceptance/timer ROMs (div_write, rapid_toggle, tim00/01/10/11 and their `_div_trigger` variants, tima_reload, tima_write_reloading, tma_write_reloading) pass headless with serial bytes 3, 5, 8, 13, 21, 34; plus `cargo test -q -p gb-core --test timer` (6 tests: boot-phase falling edge from the $AB00 counter, DIV-write and TAC-change ticks, reload delay, cycle-B overwrite, cycle-A cancel). Seen red before the change (12/14 fail under the old accumulator, 2 reload-write ROMs last) and green after (13/13 + 6 passed)
- **mem_timing-access** (M4): `cargo test -q -p gb-core --test mem_timing_access` — a synthetic ROM calibrates TAC (bit 7) so the next TIMA falling edge falls in the last M-cycle of `LD A,($FF05)`; the read must see the incremented TIMA ($80, not $7F). Seen red before the change (left: 127, right: 128) and green after; the ROM-level leg is `./checks/acceptance-m4.sh` (Blargg's multi-ROM `Passed all tests` over `--serial`) and the three individuals (`01-read_timing`, `02-write_timing`, `03-modify_timing` → `Passed` each)
- **dma-interrupts** (M4b): `./checks/run-mooneye.sh $(find test-roms/mooneye -type f \( -name 'basic.gb' -o -name 'reg_read.gb' -o -name 'sources-GS.gb' -o -name 'ie_push.gb' -o -name 'if_ie_registers.gb' -o -name 'intr_timing.gb' -o -name 'ei_sequence.gb' -o -name 'ei_timing.gb' -o -name 'di_timing-GS.gb' -o -name 'halt_ime0_ei.gb' -o -name 'halt_ime1_timing.gb' -o -name 'rapid_di_ei.gb' -o -name 'div_timing.gb' -o -name 'boot_regs-dmgABC.gb' \) | sort)` — all 14 Mooneye DMA/interrupt ROMs pass headless (serial bytes 3, 5, 8, 13, 21, 34); plus `cargo test -q -p gb-core --test dma_interrupts` (6 tests: IF $E0 mask / IE raw, EI one-instruction delay, DI cancels pending EI, ie_push high-byte-push cancellation to old SP, DMA one byte per M-cycle with HRAM-only access, $FE/$FF DMA sources read the WRAM mirror). Seen red before the change (6/14 Mooneye, 4/5 unit tests; `di_timing-GS` failed on CPU/PPU chunk drift until per-step interleave) and green after (14/14 + 6 passed)
- **mbc1-ram-bank** (M2): `cargo test -q -p gb-core --test mbc1_ram_bank` — synthetic
  MBC1 carts (Mmu API): on the 64 KiB ROM / 8 KiB RAM header of Mooneye's
  `ram_64kb.gb`, mode 1 + secondary register $03 must not move $A000 (upper bits
  ignored on a single-bank RAM cart), while a 32 KiB RAM cart banks $A000
  independently per secondary register; seen red before the fix (1 failure:
  `left: 255, right: 66`) and green after (2 passed). The real-ROM leg is
  `./checks/acceptance-m2.sh` (all MBC1 except `multicart_rom_8Mb` + all MBC5
  pass the Fibonacci serial protocol; `ram_64kb.gb` sent `66` ×6 before).

- **ppu-reference** (M3b): `cargo test -p opengb --test ppu_reference` — runs the real
  binary 600 frames on roms/dmg-acid2.gb and compares the screenshot to
  test-roms/reference-dmg.png with the independent `checks/png.py cmp` (never this
  program's own output); skips when the reference is absent so a fresh clone stays
  green. Seen red on the pre-M3b PPU (blank screenshot) and on a deliberately
  corrupted reference (1-pixel corruption → "DIFF 1 pixel", test fails).
- **term-render** (M4): `cargo test -p opengb --test term_render` — half-block
  rendering of the 600-frame dmg-acid2 picture judged against
  test-roms/reference-dmg.png (png crate decode; lit/unlit = the rule
  `openloop look` decodes captures by: ▀▄█ vs anything else, background = most
  common colour), plus exact characters on a synthetic frame; skips when the
  reference is absent. Seen red on a one-pixel white→black corruption of the
  reference (mismatch 1 vs 0).
- **term-mode** (M4/T2): `cargo test -p opengb --test t2_scale && cargo test -p
  opengb --test term_mode` — T2 scale-to-fit: the real binary on a raw 80×40
  pty draws (no "too small" refusal) a picture of exactly 80×36 painted cells +
  a status row, and its rebuilt 80×72 shade image equals a headless
  --screenshot of the same frame count downscaled 2×2 (darkest pixel of each
  block) with exact RGB values (independent reader, never our own capture);
  the piped no-tty run stays one line + exit 0 and no longer claims the old
  160x73 minimum. checks/m4.sh's small-terminal gate judges an 80×40 play
  capture structurally (`frame 80x72` + ≥1 shape, per the gif ruling) while
  the full-size strict lookgate vs reference-dmg.png stays unweakened. Seen red
  on the pre-T2 binary: "terminal too small: needs 160x73, got 80x40" — no
  picture at all.
- **joypad** (M4): `cargo test -p gb-core --test joypad` — $FF00 select/read
  against the Pan Docs "Joypad Input" bit table (bit5 $10 → buttons SsBA,
  bit4 $20 → d-pad, pressed = 0, $30 → $F, groups don't leak). Seen red with
  A/B swapped in read_joypad ("left: 6, right: 5").
- **serial-special** (M5a): `./checks/fetch-test-roms.sh && cargo run -q -p
  opengb -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb |
  grep -q Passed` — Blargg's own "Passed" string over the emulated link cable
  (the same assertion lives in `cargo test -p opengb --test serial`, which
  skips when the ROM is absent). Seen red pre-M5a ("unknown flag --serial",
  exit 1), then with the flag wired but the CPU broken (empty output, then the
  ROM's own "Failed #6" from the DAA test — both genuine failures).
- **individual-all** (M5b): `cargo test -p opengb --test individual` — all 11
  Blargg individual CPU ROMs must print their own "Passed" over serial at the
  default headless frames (one test per ROM; skips when a ROM is absent, so
  run `./checks/fetch-test-roms.sh` first). Seen red pre-M5b: 7 of 11 failed
  (02/03/04/07/09/10/11 — empty output, "Failed", or an alu.rs ADD overflow
  panic), and each fix was verified against the gameboy-doctor reference
  trace before the ROM passed.
- **all-in-one** (M5): `cargo test -p opengb --test all_in_one` — the
  all-in-one `cpu_instrs.gb` (MBC1) at the DEFAULT headless frames (no
  --frames, GOAL "Success looks like" 1's literal `--headless --serial`)
  must print all 11 `NN:ok` markers and end with the ROM's own `Passed all
  tests` (string present in the ROM per `strings`; skips when the ROM is
  absent). Seen red on the pre-fix 2048-frame default: "missing the ROM's
  '10:ok' marker" — output stops mid test 10.
- **instr-timing** (M6): `cargo test -p opengb --test instr_timing` — the real
  binary runs Blargg's `instr_timing.gb` headless at the default frames and the
  ROM's own `Passed` must be the exact last line (skips when the ROM is absent;
  run `./checks/fetch-test-roms.sh` first). Seen red pre-fix: the ROM's
  "Failed #255" (init_timer's overflow window missed — the timer ticked up to
  455 cycles ahead of the CPU per scanline chunk, and cycle counts were
  inflated: LDH 16 vs the table's 12, LD (HL),n 8 vs 12, (HL)-operand LD 4 vs
  8, CB (HL) 15 vs 16).
- **log-format** (M7a): `cargo test -p opengb --test log_flag` — the real
  binary's `--log FILE` writes Gameboy Doctor lines: the first line must equal
  the documented post-boot state (GOAL "Facts about the target") with PCMEM
  dumped independently from the ROM file, every line must be the 11-field
  uppercase-hex shape, and a hand-assembled probe ROM's link-cable byte must be
  $90 with `--log` and NOT $90 without it (LY reads $90 in log mode only).
  Seen red pre-M7a: "gb-cli: unknown flag --log" exit 1 on both tests.
- **log-doctor** (M7): `cargo test -p gb-core --test log_doctor` — the log gb-core
  emits through the Observer (the same path `--log` drives) must be line-for-line
  identical to the gameboy-doctor reference logs for all 11 individual cpu_instrs
  ROMs, until each reference runs out (doctor's own compare rules: 73-char
  case-insensitive lines, INITIAL_STATE on line 1; the reference comes from the
  MIT gameboy-doctor clone in git-ignored test-roms/, never recorded from our
  output; skips when the ROMs or the clone are absent). Seen red pre-fix on
  02-interrupts: our log skipped the post-HALT instruction (line 152035, OURS
  PC:C371 vs TRUTH PC:C370) — the IME-off halt wake fell through to execution
  without logging it.
- **libbet-title** (M8a): `cargo test -p gb-core --test libbet_title` — runs the
  real Libbet ROM 300 frames headless and asserts the 160×144 framebuffer is no
  longer one uniform shade (the title's shapes must appear). Pins the STAT
  interrupt-select mask: ppu.rs end_line recomputed STAT with a `0b1111_0000`
  mask that cleared bit 3 (Mode 0/HBlank select, Pan Docs FF41), so Libbet's
  `STAT=$08`-enabled STAT interrupt never set IF bit 1 and the CPU halted forever
  on a white screen. Seen red pre-fix ("framebuffer is uniform (1 shade)"), green
  after the mask preserves bits 3–7.
 Weakness note: the uniformity assertion alone
   is a weak criterion (any non-uniform frame passes) — M8a is not covered only
   by it, since m8.sh's lookshape/cmp gates judge the real picture, so no
   strengthening item; do not treat this bullet as the render gate.
- **help** (M9): `cargo test -p opengb --test help` — the real binary's `--help`
  exits 0 and lists the flags GOAL.md documents (`--info`, `--headless`,
  `--frames`, `--screenshot`, `--serial`, `--log`) plus the key map (Backspace =
  Select); `--version` prints the manifest version (the PLAN ruling's local
  release proof — expected value is cargo's CARGO_PKG_VERSION from the root
  Cargo.toml, never gb-cli's own output); a no-ROM run points at that usage
  instead of a bare "no ROM given". Seen red pre-change: "gb-cli: unknown flag
  --help" / "unknown flag --version" exit 1, and the no-args message "gb-cli:
  no ROM given" with no hint.
- **t1-term** (T1): `cargo test -p opengb --test t1_term` — drives the real
  binary on a raw 160×80 pty the way the reporter did (wait the status line,
  watch the copyright screen settle, Enter into the floor), rebuilds the raw VT
  stream in true VT order (SGR before glyph, \x1b[H homes, an unlit cell paints
  the current bg), and compares the 160×144 shade image against a headless
  `--screenshot` reference of the same frame count via `checks/png.py cmp`
  (exact values, independent reader); Enter must change the picture. Seen red
  on the pre-fix term.rs: "DIFF 382 pixels … black-over-white 382,
  white-over-black 0" (first divergent cell row 66 col 31, terminal #000000
  vs headless #FFFFFF); green after: "identical".
- **t1-repro** (T1): `python3 checks/t1_repro.py` — the T1 reproduction as a
  runnable check: drives the real binary on a raw 160×80 pty the way the
  reporter did (wait the status line, settle the copyright screen, Enter into
  the floor), rebuilds the raw VT stream in true VT order and compares the
  160×144 image against a headless `--screenshot` reference of the same frame
  count with `checks/png.py cmp` (exact, independent reader; never our own
  capture). Seen red on a deliberately corrupted reference (`T1_REPRO_REF`
  pointing at a white→black-flipped copy: "DIFF 2491 pixels … first divergent
  cell: row 0 col 0: terminal #FFFFFF vs headless #000000" rc1), and in
  `cargo test -p opengb --test t1_term` while the script was absent
  ("checks/t1_repro.py is absent"); green after: "png.py cmp: identical".
- **t1-repro-sizes** (T1 reopening): `python3 checks/t1_repro_sizes.py` — the
  reporter's reopened fault reproduced at the sizes they tried (160×80, 180×80,
  250×110, 100×40): raw ptys, wait the status line, watch the copyright screen
  settle, rebuild each raw stream in true VT order and compare the first drawn
  frame and the settled picture exactly against headless `--screenshot`
  references of the same frame counts (PIL readback; block-max downscale for
  the scaled sizes; never our own capture). Seen red on a deliberately
  corrupted reference (`T1_REPRO_SIZES_BAD=1`: "160x80 first frame: 23040 px
  differ; first divergent cell: row 0 col 0: terminal #FFFFFF vs headless
  #000000" rc1); green on the current tree at all four sizes ("t1-repro-sizes:
  ok — all 4 sizes match their headless references") — the reopened fault does
  not reproduce on raw ptys; reported premise-false for the lead to rule on.
- **t1-ux** (T1 re-check): `python3 checks/t1_ux.py` — the item's own check:
  fresh start, watch the copyright screen from the FIRST drawn frame untouched,
  Right/X/Right/Enter one at a time with pauses (picture must react), `q` quits
  clean (rc 0, terminal restored, one clear-screen total); first frame and
  settled picture compared exactly (PIL readback) against fresh headless
  `--screenshot` references at all 4 reporter sizes. Seen red while the file
  was absent (rc2 "No such file or directory") and on a wrong input
  (`T1_ROM=/tmp/does-not-exist.gb`: "t1-ux: FAIL — ROM not found" rc1); green
  on the current tree: "t1-ux: ok — launch, first frame, keys with pauses,
  clean exit, terminal==headless at all 4 reporter sizes" rc0.
- **kitty-graphics** (T3): `cargo test -p opengb --test kitty_graphics` — the real
  binary on a raw pty answers the protocol's documented probe (APC query action
  `a=q` + DA1) and CSI 14t with a known 640×576 pixel window, then 150 complete
  APC G image chunks must arrive; the test decodes the base64 payloads itself and
  compares the newest image pixel-exact against a headless `--screenshot` of the
  same frame count, nearest-upscaled ×4 by the window's whole-number scale (the
  headless run is the reference, never our own capture), and asserts the frame is
  not blank. Evidence: `.git/openloop-evidence/kitty_graphics{.png,.ref.png,.txt}`.
  Seen red on the pre-T3 binary ("the binary never sent the documented probe
  (APC query action a=q) — no kitty detection"); mid-development the same compare
  caught two real scaling bugs — a missing vertical replication ("276480 !=
  1105920" decoded bytes) and a row-tiled horizontal loop (frame-80 text band
  6624 px) — both invisible on blank frames; green: "frames=150 … diff 0 px".
- **gfx-alt** (T3): `cargo test -p opengb --test gfx_alt` — when the kitty APC
  probe is unanswered, the binary must fall down the cascade on the same tty:
  sixel = DA1 answered with level code 4 (xterm ctlseqs), then 150 complete DCS
  sixel images whose decoded per-pixel register assignment matches the headless
  `--screenshot` shade grid (register↔shade bijection within Sixel's 1%
  quantization); iTerm2 = `OSC 1337;Capabilities` Feature Reporting advertising
  FILE `F`, then 150 `OSC 1337;File=` PNG frames decoded and compared exact
  against the headless gray→RGB grid; and a plain pty (nothing answered) must
  keep the half-block path (glyphs, no APC/DCS/File= output). Headless runs are
  the reference, never our own capture. Seen red on the pre-T3 binary ("the
  binary never re-queried DA1 after the unanswered APC probe — no sixel query" /
  "the binary never asked iTerm2 Feature Reporting after the unanswered probe —
  no iTerm detection"); mid-development the unclaimed-pixel compare caught a
  real encoder fault — the RLE path wrote the sixel char's decimal code
  (`!160126`) instead of the char (`!160~`); green: "3 passed".
- **t2-sizes** (T2 reopen): `cargo test -p opengb --test t2_sizes` — the real
  binary on raw ptys at the reporter's reopened sizes (250×110, 180×80,
  100×40): the rebuilt picture (true-VT-order rebuild of the raw stream) must
  equal a headless `--screenshot` of the same frame count downscaled by the
  integer-scale rule (largest whole-number scale s ∈ {1,2,4,8} that fits,
  uniform s×s blocks, darkest per channel; exact RGB, independent reader,
  never our own capture), with no unpainted cells inside the picture and a
  readable status row. Seen red on the pre-fix binary (fractional scale):
  "250x110 … diff 2241 px / 180x80 … diff 1390 px / 100x40 … diff 436 px";
  green after: "3 passed". `python3 checks/t1_repro_sizes.py` stays green
  under the new rule in the same increment ("ok — all 4 sizes").
- **t5-sizes** (M4/T5): `python3 checks/t5_sizes.py` — the permanent lock at the
  reporter's size 173×56 (the premise-false ruling's green ratchet: the fault
  does not reproduce on this tree — NOTES [t5] 1219, wiki Terminal Graphics —
  so no red-first test exists; this check locks the size forever). Raw pty at
  173×56 with nothing answering the probes (the reported half-block path), wait
  the status line, let the title settle, rebuild the raw VT stream in true VT
  order with the proven checks/t1_repro_sizes.py parser (never a new scratch
  parser), compare the first drawn frame and the settled picture exactly against
  a fresh headless `--screenshot` of the same frame count downscaled by the
  integer-scale rule (uniform s×s blocks, darkest per channel, exact RGB,
  independent reader: PIL — never our own capture); asserts the 160:72 shape at
  a whole scale, no unpainted cells inside the picture, no clipping, a readable
  black-on-white status row. Seen red on a deliberately corrupted reference
  (`T5_SIZES_BAD=1`: "first frame: 5760 px differ; first divergent cell: row 0
  col 0: terminal #FFFFFF vs headless #000000" rc1); green on the current tree:
  "t5-sizes: ok — 173x56 matches its headless reference (shape, painted,
  status)" rc0. `cargo test -p opengb --test t2_sizes` ("3 passed") and
  `python3 checks/t1_repro_sizes.py` ("ok — all 4 sizes") stay green in the same
  increment. Evidence: `.git/openloop-evidence/t5_sizes.txt`.
- **t5-ux** (T5 re-check): `python3 checks/t5_ux.py` — the reporter's own steps
  end to end at 173×56 on a raw pty with nothing answering the probes (the
  half-block path): watch the title from the first drawn frame, confirm the
  rebuild equals a fresh headless `--screenshot` reference downscaled by the
  integer-scale rule exactly (160:72 shape, painted, readable status row),
  then `q` quits clean (rc 0, terminal restored). Restored from orphan commit
  `01aa7ec` (`git show 01aa7ec:checks/t5_ux.py`, sha256
  `677617d9f8bffdece91c0ecaf13ab95ccead06b4d42a9107e95d81fb532ac4c7`
  verified on the restored copy, then only the binary-selection defaults
  renamed `gb-cli` → `opengb` per GOAL.md); not retired to `t5-sizes`, which
  only locks the 173×56 geometry, not this first-frame/`q` re-check. Seen red
  while the file was absent (rc2 "No such file or directory") and on a wrong
  input (`T5_ROM=/tmp/does-not-exist.gb`: "t5-ux: FAIL — ROM not found" rc1);
  green on the current tree: "t5-ux: ok — 173x56 no-graphics title legible
  (shape, painted, status, headless parity) and `q` quits clean" rc0.
  Evidence: `.git/openloop-evidence/t5_ux.txt`.
- **t4-strobe** (T4-a): `cargo test -p opengb --test t4_kitty -- t4_strobe` — the
  real binary on a raw pty answering the kitty probe the way kitty does
  (checks/t4_kitty_pty.py: APC `a=q` + DA1, CSI 14t/16t), status line waited, title
  settled, Enter into the floor one key at a time with pauses, then the raw stream's
  geometry judged: exactly one full-screen clear for the whole run (entry only) and
  every image preceded by exactly one delete (no accumulation), q clean. Seen red on
  the pre-fix tree ("image #1 arrived with 0 deletes before it — the previous image
  is not deleted exactly once (69 images, 0 deletes)"); green after the per-frame
  delete: "t4-strobe: ok — settled at 67 frames, Enter reached the floor, 69 images
  each deleted exactly once, 1 full-screen clear total (entry only), q clean".
  Evidence: `.git/openloop-evidence/t4_strobe.txt`.
- **t6-kitty** (T6): `python3 checks/t6_kitty.py` — the T6 reproduce harness in a
  real kitty window: the ticket's scenario (`openloop play --terminal kitty --size
  165x75`: wait LIBBET, sleep 3, screen the title, watch 5s, Enter, sleep 3,
  watch 5s, sleep 6, screen the play picture, Right/X/Right one key at a time with pauses,
  q, ended — the watch steps guard flicker/blank/empty via the play rc). The
  `sleep 3` after Enter lets the fade-in after Start settle before the watch
  (without it the watch catches white fade-in frames and reports flicker on a
  correct build, since catch-up pacing now keeps game time at real time). The
  title screenshot's picture region — top-left 160s×144s, s =
  min(W//160, H//144), the image anchored at the cursor home — must equal a
  fresh headless `--screenshot` of a headless-verified static phase (white boot
  f40, title A f240 static f110–f360, phase B f700; probes verified identical)
  downscaled by s, exact RGB, independent PIL reader, never our own capture.
  The play screenshot is judged as the tutorial floor instead of a static
  phase: catch-up pacing reaches the floor by then, and the floor is seeded
  per boot (`rand() ^ nmis` at Start, so no headless replay is pixel-identical
  — the same reason `checks/m8.sh` judges the floor structurally); it must be
  four shades, cover >= 120 non-white rows, and differ from the title. Fails
  on a black picture region (the picture never appears — the T6 defect:
  1683330 px shade 0, lead trace 06:54), on blank/half-drawn/mid-fade samples
  (no reference matches), and on a non-zero play rc. Negative control:
  T6_KITTY_BAD=1 flips the references white<->black — red ("22572 px differ"
  vs the title reference). Unit lock: checks/test_t6_kitty.py
  (blank/half-drawn/match verdicts, floor judge).
  Evidence: `.git/openloop-evidence/t6_kitty.txt`.
- **t6-kitty-picture** (T6): `cargo test -p opengb --test t6_kitty` — the T6
  reproduce+fix lock: the real binary on a pty answering with real kitty
  0.32.2's exact bytes (checks/t6_kitty_pty.py: probe → `ESC_Gi=31;OK` + DA1
  `ESC[?62;c`, CSI 14t/16t), judging the raw stream: detection settles once
  (one probe), every image preceded by exactly one delete (t4's cadence), the
  deleted id is never the previously displayed image id (the no-blank
  invariant — deleting the displayed id blacks the screen for the whole
  upload, which is why the picture never appeared in real kitty), the picture
  area non-blank and exactly equal to a headless `--screenshot` of the same
  frame count upscaled by the window's whole-number scale (independent png
  reader). Seen red pre-fix ("image #1 deleted the image id 1 it replaced —
  the displayed picture is removed before its replacement is complete").
  Evidence: `.git/openloop-evidence/t6_kitty.txt`.
- **tmux-fallback** (M4/M8 regression): `cargo test -p opengb --test tmux_fallback`
  — with TMUX set (the env tmux puts in every pane process) and tmux's own DA1
  answer (`ESC[?1;2;4c`, level 4, captured from a real tmux 3.4 pane) injected
  on the tty, the binary must keep the half-block picture + status line and send
  no graphics rung (no DCS sixel, no kitty frame, no File= image) — the pane's
  text-only readers (capture-pane, scrollback) are blind to the rungs, which is
  what blanked the six play-based gates; seen red on the pre-fix binary ("the
  tmux pane took the sixel rung (DCS sixel data): the picture is blank to
  capture-pane"); green after: "1 passed". The rungs stay for terminals that
  speak them directly: `--test gfx_alt` (3 passed) and `--test kitty_graphics`
  (1 passed) on raw ptys without TMUX.
- **battery-sav** (M5): `cargo test -q -p gb-core --test battery_ram -p opengb --test battery_sav` — core: `has_battery` for exactly $03/$0F/$13/$1B/$1E, 32 KiB `cart_ram` round-trip byte-for-byte (visible via $A000, writes land back), wrong-size loads rejected leaving RAM untouched; CLI: a header-patched MBC1+RAM+BATTERY ROM writing $42 to $A000 gets a 32768-byte `.sav` with $42 at byte 0, a reader ROM serialises the saved $42 on restart, a 100-byte `.sav` gives exactly one warning line (mentions `.sav`, no panic) and a fresh rewrite at 32768, a non-battery ROM writes no `.sav`. Seen red before the change (core: `no method named load_cart_ram`; CLI: no `.sav` written, 0 warning lines) and green after (3 + 3 passed). The ROM-level gate is `./checks/acceptance-m5.sh` (Renegade Rush 8192 + $03 32768 + wrong-size warning + non-battery).
- **pause** (M6a): `cargo test -q -p opengb --test pause` — status line lists `p: pause` and no `PAUSED` unpaused; `screen_text_paused(..., true)` status says `PAUSED` while picture rows stay identical to unpaused; at 160×80 the status is line 73. The live gate is the PLAN check: `openloop play --size 160x80` on `roms/libbet.gb` — `p` then `screen` shows `PAUSED` and head-72 picture bytes identical to the pre-`p` capture, second `p` clears `PAUSED`. Seen red before the change (no `screen_text_paused`/`screen_text_sized_paused`, 6 compile errors; no `p` in status) and green after (3 passed; play 11 steps passed, `cmp -s` picture identical, `grep -q PAUSED` on the before/resumed captures rc 1).
- **info-tobu** (M7a): `cargo test -q -p opengb --test info_tobu` — real binary `--info` on the committed `roms/tobu.gb` asserting the full five-line output (`TOBU` / `MBC1+RAM+BATTERY` / 256 KiB / 8 KiB / checksum ok), plus synthetic headers asserting MBC1 $01/$02/$03 → `MBC1` / `MBC1+RAM` / `MBC1+RAM+BATTERY`. Seen red before the change (2 failures: bare `MBC1` for $02/$03) and green after (2 passed). The ROM's sha1 (`8a8f3c1f21f903ea5a7df8fc8b0a6aa5a602e150`) is checked by the PLAN M7a gate itself.
- **dump-state** (M7b-2a): `cargo test -q -p gb-core --test dump_state && cargo build --release -p opengb && ./target/release/opengb --headless --frames 600 --dump-state /tmp/opencode/tobu-dump.txt roms/tobu.gb && grep -q '^pc=' /tmp/opencode/tobu-dump.txt && grep -q '^halted=' /tmp/opencode/tobu-dump.txt && grep -q '^ime=' /tmp/opencode/tobu-dump.txt && grep -q '^lcdc=' /tmp/opencode/tobu-dump.txt && grep -q '^ly=' /tmp/opencode/tobu-dump.txt && grep -q '^stat=' /tmp/opencode/tobu-dump.txt && grep -q '^vram_nonzero=' /tmp/opencode/tobu-dump.txt && grep -q '^oam_nonzero=' /tmp/opencode/tobu-dump.txt && grep -q '^rom_bank=' /tmp/opencode/tobu-dump.txt && grep -q '^rom_bank_hi=' /tmp/opencode/tobu-dump.txt && grep -q '^mode1=' /tmp/opencode/tobu-dump.txt` — synthetic MBC1 cart: `Mmu::debug_state(&cpu)`/`Gb::debug_state()` report exactly the set pc/halted/ime, io_set LCDC/LY/STAT, 2 VRAM + 1 OAM non-zero bytes, rom_bank 5/hi 2/mode1, plus power-on state; render() is exact key=value lines. Seen red before the change (no `debug_state`) and on a deliberately wrong pc (0x0151: 1 failed); green after (2 passed; Tobu 600f dump printed all 11 keys).
- **serial-timing** (M7b-2): `cargo test -q -p gb-core --test serial_timing --test serial` — internal-clock $81 completes only on the 4096th tick (byte + IF bit 3 + SC bit 7 clear), external-clock $80 never completes in 100,000 ticks, clearing SC bit 7 cancels, clear-then-rearm restarts with the new SB, a mid-flight bit-7-set rewrite does not restart, successive transfers stay in order. Seen red before the change (5 of 6 failed: instant emission) and green after (6 + 3 passed); regressions: Mooneye timer/interrupts/oam_dma 17 PASS, `mem_timing` `Passed all tests`, Tobu 1916-frame screenshot `identical` to greyscaled `screenshot1.bmp`.
- **plan [checks] Retire/repoint the M7b-2 done-gate check: do not re** retired (superseded by `serial-timing`): the 600-frame `identical` demand is the wrong phase — Tobu is on its logo at 600 frames (DIFF 12308) and the title only appears ~1916 frames (wiki: State of M7); the serial fix is pinned by `serial-timing` and the title is judged at 1916 frames in `checks/acceptance-m7.sh`, so no 600-frame `identical` check is restored.
- **m10-local** (M10 [ux]): `./checks/m10_local.sh` — proves release play locally from a fresh clone with the `opengb` binary (GOAL.md: "The command is now `opengb` … `gb-cli` is not kept as a second name"): plays `roms/libbet.gb` through `openloop play --size 160x80 --pace 0` with the fresh clone's RELEASE `opengb` binary at t6 floor-entry timing (title responsive ~9 s in, Start, ~12 s to the seeded floor — a single Enter right after `wait LIBBET` lands in the copyright phase, NOTES part-3); the key leg requires at least one of Up/Right/Down/Left to differ from the rest capture (the floor is seeded `rand() ^ nmis`, so one direction can be walled); the picture leg is re-specced from the old `lookshape.py 64` — unreachable on the current build (play scene tallest 82x13, headless floor 160x51; NOTES part-3 re-verification) — to a t6-style structural floor judge (`python3 checks/m10_local.py`, unit-locked by `checks/test_m10_local.py` and `checks/test_m10_local_script.py`): white field (the title/copyright phases are #000000), >=90 non-white rows (measured 98-111 across three boots), >=36 rows carrying the floor's ladder/track band (>=64 black px; measured 45-49), and the picture differs from the title capture (Start advanced the game). The workflows/version/README/CHANGELOG proof is NOT re-run here — it stays in `ci-local` and `acceptance-m10`, which the DONE gate runs anyway, so the gate builds the fresh clone once, not twice (nothing is weakened). No tag, push, merge or published release is required or permitted (PLAN.md header local-proof ruling).
- **ci-local** (regression [ci]): `./checks/acceptance-m10.sh && ./verify.sh` — the local proof for CI: `acceptance-m10.sh` parses every workflow, checks the `v*` release trigger + `opengb` asset, greps `ci.yml` for the Mooneye fetch/run and `mem_timing` legs and the Blargg fetch, and re-proves the version from a fresh clone; `ci.yml` also installs `python3-pil` before its `./verify.sh` run (the step that fixed the pushed Pillow-less failure); `./verify.sh` then runs the workspace tests/lint/format locally. `openloop ci` is not used: it only reports the last pushed run, which no check may require, and the Node.js 20 deprecation warning on `actions/*@v4` is informational, not a failure. No check may require a pushed tag, merge or published release (PLAN.md header local-proof ruling).
- **plan M7b-1 Diagnose the Tobu white title screen: NOTES.md records** retired (superseded by `serial-timing`): the diagnosis is already recorded in NOTES.md "M7b-2b diagnosis" — `--dump-state` at 60/300/600 frames shows `pc=006B … vram_nonzero=0 oam_nonzero=0` and the 600-frame screenshot is all-white, because `Mmu::write`'s SC ($FF02) arm set IF bit 3 and emitted `serial_out` on the SC write itself, so Tobu's external-clock SC=$80 writes starved the CPU before main code ran; the fix is pinned by `serial-timing`.
- **plan M7-move Tobu Left/Right move: keep the existing 1916-frame `** retired (superseded by `m7-move`): the sleep-based leg passed on a correct build for the wrong reason — pre captures already drifted 18–38 diff lines across runs from auto-scroll/frame drift (NOTES.md [M7-move]). `m7-move` uses deterministic `--input` replays from the same frame, requires a repeated control run to be `identical`, and requires all three pairwise diffs via independent `checks/png.py`.
- **plan M7-dash-cardinal Tobu dash in 4 cardinal directions: extend** retired (superseded by `m7-dash-cardinal`): sleep-based terminal captures drift in phase, so a screen change after a tap cannot isolate the dash. `m7-dash-cardinal` diverges paired `--input` runs at frame 2200 by exactly the A bit `0x01` (Tobu's `KEY_DASH`), requires a repeated control `identical`, and every dash differing from its paired control via independent `checks/png.py`.
- **plan M7-dash-diagonal Tobu dash in 4 diagonal directions: extend** retired (superseded by `m7-dash-diagonal`): sleep-based terminal captures drift in phase, so they cannot isolate a diagonal dash from auto-scroll. `m7-dash-diagonal` diverges paired `--input` runs at frame 2200 by exactly the A bit `0x01`, requires a repeated control `identical`, and every dash differing from its paired control via independent `checks/png.py`.
- **plan M7-high-score Tobu high score survives quit and restart: rep** retired (superseded by `m7-high-score`): a size-only `.sav` proves nothing about a score (`addScore` writes the cart-RAM score table only on `INGAME_COMPLETED`), and a 1916-frame title diff can never happen on a correct build — `initTitle`/`enterTitle` read no score table (game source, wiki: Tobu Tobu Girl). `m7-high-score` completes level 1 with `checks/tobu-highscore.input` (6200 frames) and replays it from that `.sav` to add a second entry, judged on the winscreen plus the second table entry.
- **plan M3a Wire the whole stack end to end (the CLI is a stub today** retired (superseded by `stack-end-to-end`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run (no such package in the workspace); `stack-end-to-end` runs the same 3-frame headless stack as `opengb` and strengthens the gate from `test -s` to a Pillow read-back asserting exactly 160×144.
- **plan M3b The PPU draws acid2's picture: real tiles and shades app** retired (superseded by `ppu-reference`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `ppu-reference` runs `opengb` 600 frames on `roms/dmg-acid2.gb` and requires an exact `checks/png.py cmp` against `test-roms/reference-dmg.png`, strictly stronger than a 60-frame non-blank check.
- **plan M5a First individual CPU test passes (simplest ground truth** retired (superseded by `serial-special`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `serial-special` runs the same Blargg `01-special.gb` as `opengb --headless --serial` and requires the ROM's own `Passed` over serial.
- **plan M5b All 11 individual CPU tests print `Passed` (check: ./che** retired (superseded by `individual-all`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `individual-all` (`cargo test -p opengb --test individual`) requires all 11 Blargg individual CPU ROMs to print their own `Passed` over serial via `opengb`, one test per ROM.
- **plan M7a `--log FILE` writes Gameboy Doctor lines: one per execut** retired (superseded by `log-format`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `log-format` (`cargo test -p opengb --test log_flag`) requires the first `--log` line to equal the documented post-boot state with PCMEM dumped independently from the ROM file, strictly stronger than a first-line regex.
- **t4-ux** (T4-b/T4-c): `python3 checks/t4_ux.py` — the T4 re-check on a raw pty answering the kitty probe (checks/t4_kitty_pty.py) with the release `opengb` binary: settle the title/copyright, Enter into the floor one key at a time with pauses, resize wider mid-play, help row, q. Judges the raw stream: <= 1 full-screen clear total, every image deleted exactly once, no stale pixels outside the picture area after the resize, the help/status line in full on one row, the settled picture exactly equal to a headless `--screenshot` of the same frame count, q clean. Seen red on the pre-fix tree (strobe cadence D=0/I=234; resize/help/q failures) and green on the current tree ("t4-ux: ok — settle+parity, no strobe (1 clear), resize rebuild, help row, q clean", D=I=440). Evidence: `.git/openloop-evidence/t4_ux.txt`.
- **clean-exit** (clean exit): `cargo test -q -p opengb --test clean_exit` — drives the real `opengb` binary on a raw 160x80 pty (script(1) + stty), waits for the status line, presses `q`, and asserts the child exits 0 with no `terminal size unknown` or `terminal failed` anywhere in the captured stream. Seen red before the fix (the stream ended `opengb: terminal size unknown — run opengb in a terminal` after a clean quit, because `run_terminal` fell through `term::run()`'s Ok into `too_small(None)`), green after returning on the Ok path.
- **plan (T1) reproduce under a raw pty and fix it in the same increm** retired (superseded by `t1-term`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `t1-term` (`cargo test -p opengb --test t1_term`) drives the same raw-pty scenario against the built `opengb` binary and compares the terminal picture exactly against a headless reference.
- **plan (T1) [ux] re-check (T1): a tester follows the report's own s** retired (superseded by `t1-ux`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` release binary no longer exists; `t1-ux` (`python3 checks/t1_ux.py`) runs the same first-frame/keys/clean-exit scenario against the release `opengb` binary at all four reporter sizes and compares first frame and settled picture exactly against fresh headless references.
- **plan (T3) kitty graphics: detect a kitty-family terminal with the** retired (superseded by `kitty-graphics`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `kitty-graphics` (`cargo test -p opengb --test kitty_graphics`) decodes the kitty frames on a raw pty and compares them pixel-exact against a headless `--screenshot` of the same frame count.
- **plan (T3) sixel + iTerm + fallback: when the APC G probe is not a** retired (superseded by `gfx-alt`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `gfx-alt` (`cargo test -p opengb --test gfx_alt`) covers the sixel, iTerm2 and half-block fallback rungs on raw ptys against headless references, exactly as the old form did under the new name.
- **plan (T2) integer-scale fallback: every window size shows a clean** retired (superseded by `t2-sizes`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `t2-sizes` (`cargo test -p opengb --test t2_sizes`) rebuilds the picture at 250x110/180x80/100x40 and requires exact equality with a headless reference downscaled by the integer-scale rule.
- **plan (T2) scale-to-fit terminal picture (goal change — ACCEPTANCE** retired (superseded by `t2-sizes`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` release binary no longer exists; `t2-sizes` proves the same 80x40 picture (and the other reporter sizes) pixel-exact against headless references instead of a structural `look` shape alone.
- **plan (T4-a) fix (urgent): kitty strobe — the whole Libbet picture** retired (superseded by `t4-strobe`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form cannot run; `t4-strobe` (`cargo test -p opengb --test t4_kitty -- t4_strobe`) judges the raw kitty stream for exactly one entry clear and exactly one delete per image, q clean.
- **plan (T4-b) fix (urgent): kitty resize staleness — after a window** retired (superseded by `t4-ux`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form (`cargo test -p gb-cli --test t4_kitty -- t4_resize`) cannot run and the `t4_resize` test no longer exists; `t4-ux` (`python3 checks/t4_ux.py`) resizes the pty wider mid-play and judges that no stale pixels remain outside the new picture area.
- **plan (T4-c) fix (urgent): kitty help line drawn in two pieces (ha** retired (superseded by `t4-ux`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form (`cargo test -p gb-cli --test t4_kitty`) cannot run and the `t4_status` test no longer exists; `t4-ux` requires the help/status line in full on one row and the final picture exact against a headless `--screenshot`.
- **plan (T5) [ux] re-check (T5): a tester follows the report's own s** retired (superseded by `t5-ux`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the pre-rename `checks/t5_ux.py` form cannot run as restored; `t5-ux` (`python3 checks/t5_ux.py`) is the same first-frame/`q` re-check restored from orphan `01aa7ec` with only its binary-selection defaults renamed to `opengb`.
- **plan (T6) reproduce+fix test-first (urgent): real-kitty picture n** retired (superseded by `t6-kitty-picture`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` crate form (`cargo test -p gb-cli --test t6_kitty`) cannot run; `t6-kitty-picture` (`cargo test -p opengb --test t6_kitty`) is the same picture test under the `opengb` name, and the old form's `./verify.sh` leg is covered by the gate's own `./verify.sh`.
- **plan regression [ci]: GitHub CI fails on the pushed branch: workf** retired (superseded by `ci-local`): `openloop ci` only reports the last pushed run, which no check may require (PLAN.md header local-proof ruling); the pushed failure was the Pillow-less `verify.sh` run, already fixed in `ci.yml`, and the Node.js 20 deprecation warning on `actions/*@v4` is informational, not a failure. `ci-local` (`./checks/acceptance-m10.sh && ./verify.sh`) proves the workflows parse, CI fetches/runs Mooneye + `mem_timing`, and the Pillow step locally, with the `opengb` command GOAL.md renames to ("The command is now `opengb` … `gb-cli` is not kept as a second name").
- **plan fix: [ux] arrows do nothing on the play floor — at 173x56 th** retired (superseded by `t1-ux`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` release binary no longer exists, and a single `Up` on a seeded floor can be walled (same reasoning as the existing do-not-roll retirement: the floor layout is seeded `rand() ^ nmis`, NOTES.md [m8]). `t1-ux` (`python3 checks/t1_ux.py`) proves keys change the picture at all reporter sizes.
- **plan M8a Libbet boots to its start screens in the terminal — the** retired (superseded by `libbet-title`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `cargo run -q -p gb-cli` play leg cannot run; `libbet-title` (`cargo test -q -p gb-core --test libbet_title`) is the unchanged title-screen assertion proved against `opengb`.
- **plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a** retired (superseded by `m8-renegade-play`): PLAN.md's shape note says `checks/m1.sh`–`m9.sh` are the previous goal's scripts under a different numbering and are not reused or re-run by this plan; the current M8 is Renegade Rush, proved by `m8-renegade-play` (`./checks/acceptance-m8.sh` plus `cargo test -q -p opengb --test renegade_play`) against the release `opengb` binary with an exact `down2` title compare, deterministic `--input` movement, and `.sav` persistence — not by the old Libbet play script.
- **plan fix: [ux] clean exit prints no error — after `q`/`Esc` quits** retired (superseded by `clean-exit`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` release binary no longer exists; `clean-exit` (`cargo test -q -p opengb --test clean_exit`) asserts the same silence on `q` against the `opengb` binary on a raw pty. This was not rename-only: the old check failed on the current build (the message really was printed after a clean quit), so the fall-through in `run_terminal` was fixed in the same increment.
- **plan fix: [ux] arrows do not roll Libbet on the play floor — Up/R** retired (superseded by `t1-ux`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the `gb-cli` release binary no longer exists, and the all-four-directions-in-1s demand is not a correct-build invariant — a seeded floor can wall a direction (NOTES.md [m8]: the floor layout is seeded `rand() ^ nmis`). `t1-ux` proves keys change the picture at all reporter sizes.
- **plan M10 [ux] Release play: a fresh tester, blind to the author's** retired (superseded by `m10-local`): GOAL.md says "The command is now `opengb` … `gb-cli` is not kept as a second name", so the gate's fresh-clone `gb-cli` binary cannot be played; and per PLAN.md's header local-proof ruling no check may require a tag, push, merge or published release. `m10-local` (`./checks/m10_local.sh`) proves release play locally from a fresh clone with the release `opengb` binary — a fresh-clone `openloop play --size 160x80 --pace 0` on `roms/libbet.gb` whose picture leg is the re-specified t6-style structural floor judge (the old `lookshape.py 64` is premise-false on the current build: play scene tallest 82x13, headless floor 160x51 — NOTES part-3); the workflows/version proof stays in `ci-local`/`acceptance-m10`, which the DONE gate runs anyway, so the fresh clone is built once, not twice. `version-bump` alone is not a successor: it proves the version, not play.
- **m7-move** (M7-move): `./checks/acceptance-m7.sh` plus `cargo test -q -p opengb --test tobu_move` — keeps the 1916-frame `screenshot1.bmp` title leg and replaces the sleep-based `openloop play` movement leg (rejected: pre captures drifted 18–38 diff lines across runs, so cross-run cmp was explained by auto-scroll alone) with three deterministic `--input` runs on fresh ROM copies: `checks/tobu-move-control.input` (Start `0x08` at 1912 and 2032, no direction), `tobu-move-left.input` (adds `2200 0x20`) and `tobu-move-right.input` (adds `2200 0x10`), each held through frame 2260; a repeated control run must be `identical` (replay, not drift) and control vs Left, control vs Right and Left vs Right must all differ via independent `checks/png.py` (prints `m7: move ok` before `m7: ok`). No emulator change was needed: `term.rs` maps Left/Right to `BTN_LEFT`/`BTN_RIGHT` and `gb-core` `read_joypad` matches Pan Docs. Seen red before the scripts (`--input cannot read .../checks/tobu-move-control.input`); deliberately wrong input: two control-input runs give `identical`, so the differ guards exit 1. Green: probe diffs ctl/left 1323px, ctl/right 1318px, left/right 246px; acceptance log `m7: move ok` + `m7: ok`; `tobu_move` 1 passed.
- **tobu-highscore-screen** (M7-high-score): `cargo build --release -p opengb && mkdir -p /tmp/opencode/ux-hs && cp roms/tobu.gb /tmp/opencode/ux-hs/fresh.gb && rm -f /tmp/opencode/ux-hs/fresh.sav && ./target/release/opengb --headless --frames 3200 --input checks/tobu-highscore-screen.input --screenshot /tmp/opencode/ux-hs/fresh.png /tmp/opencode/ux-hs/fresh.gb && cp roms/tobu.gb /tmp/opencode/ux-hs/saved.gb && rm -f /tmp/opencode/ux-hs/saved.sav && ./target/release/opengb --headless --frames 6200 --input checks/tobu-highscore.input /tmp/opencode/ux-hs/saved.gb && ./target/release/opengb --headless --frames 3200 --input checks/tobu-highscore-screen.input --screenshot /tmp/opencode/ux-hs/saved.png /tmp/opencode/ux-hs/saved.gb && ! python3 checks/png.py cmp /tmp/opencode/ux-hs/saved.png /tmp/opencode/ux-hs/fresh.png | grep -q '^identical'` (plus `cargo test -q -p opengb --test tobu_highscore_screen`) — the high score is shown where the game draws it, the high-score screen (select-menu selection 6, `_highscoreUpdateScreen` in `highscore.c`), never the title (`initTitle`/`enterTitle` read no score table). Committed `checks/tobu-highscore-screen.input` (Start `0x08` at 1912, four 10-frame Right `0x10` pulses 200 frames apart from 2100, Start `0x08` at 2900) reaches it by 3200 frames; a `.sav` scored by the 6200-frame `checks/tobu-highscore.input` run (`[24, 96, 0, 0]`) must differ from a fresh capture. Seen red before the script (`--input cannot read .../checks/tobu-highscore-screen.input`) and on a deliberately wrong input (two unscored fresh runs at 3200 frames: `identical`, guard rc 1). Green: `DIFF 201 pixels` (first score row), matching the prior scratch probe. No emulator change: `.sav` load / `--input` were already correct.
- **headless-input** (M7-move-prereq-1): `cargo test -q -p opengb --test headless_input` — `--help` lists `--input`; six malformed scripts (`bogus`, bad hex, missing mask, mask >0xFF, negative frame, extra token) exit 1 with one `--input` error line; a synthetic d-pad-polling ROM is darkest (`$E7` BGP) with `0 0x10` (BTN_RIGHT) and lightest without, judged by `checks/png.py cmp` (not identical); two Tobu `--input` runs at 120 frames (`0 0x10` / `60 0x00`, fresh `.sav` each) are `identical` via `checks/png.py`; `--input` without `--headless` exits 1. Seen red before the change (3 failed: `unknown flag --input`, no `--input` in help) and on a deliberately wrong input (`0 0xZZ` → `opengb: --input ...: line 1: mask must be a hex number`, rc 1); green after (5 passed).
- **tobu-gameplay** (M7-move-prereq-2): `cargo test -q -p opengb --test tobu_gameplay` — committed `checks/tobu-gameplay.input` presses Start (`0x08`) at frames 1912 and 2032 (held 30 frames, released at 1942/2062), mirroring the 32 s / Enter / 2 s / Enter entry in `checks/acceptance-m7.sh` from the ~1916-frame title phase; two `--input` runs at 2200 frames on a fresh ROM copy with no `.sav` carried between runs are `identical` via `checks/png.py`, and differ from a no-`--input` run at 2200 (DIFF 18222 pixels). Seen red before the change (script missing: `--input cannot read .../checks/tobu-gameplay.input`) and on a deliberately wrong input (presses at frames 100/250: screenshot `identical` to the no-`--input` run, so the differ guard fails); green after (1 passed).
- **m7-dash-cardinal** (M7-dash-cardinal): `./checks/acceptance-m7.sh` plus `cargo test -q -p opengb --test tobu_dash` — keeps the title and move legs and adds a deterministic `--input` dash leg: eight `checks/tobu-dash-*.input` scripts share the gameplay entry (Start `0x08` at 1912 and 2032) and diverge at frame 2200 by exactly the A bit `0x01` (Tobu's `KEY_DASH`): Left `0x20` vs `0x21`, Right `0x10` vs `0x11`, Up `0x40` vs `0x41`, Down `0x80` vs `0x81`, held through frame 2260; a repeated control run must be `identical` and each dash must differ from its paired control via independent `checks/png.py` (prints `m7: dash-cardinal ok` before `m7: ok`). No emulator change was needed: `term.rs` maps the arrows/X to the `BTN_*` bits and `gb-core` `read_joypad` matches Pan Docs. Deliberately wrong input: a dash script byte-identical to its control gives `identical`, so the differ guard exits 1. Green: probe diffs ctl/dash left 169px, right 583px, up 1449px, down 264px; acceptance log `m7: move ok` + `m7: dash-cardinal ok` + `m7: ok`; `tobu_dash` 1 passed.
- **m7-dash-diagonal** (M7-dash-diagonal): `./checks/acceptance-m7.sh` plus `cargo test -q -p opengb --test tobu_dashdiag` — keeps the title, move and dash-cardinal legs and adds a deterministic `--input` diagonal dash leg: eight `checks/tobu-dashdiag-*.input` scripts share the gameplay entry (Start `0x08` at 1912 and 2032) and diverge at frame 2200 by exactly the A bit `0x01` (Tobu's `KEY_DASH`): Up+Left `0x60` vs `0x61`, Up+Right `0x50` vs `0x51`, Down+Left `0xA0` vs `0xA1`, Down+Right `0x90` vs `0x91`, held through frame 2260; a repeated control run must be `identical` and each dash must differ from its paired control via independent `checks/png.py` (prints `m7: dash-diagonal ok` before `m7: ok`). No emulator change was needed: `term.rs` maps the arrows/X to the `BTN_*` bits and `gb-core` `read_joypad` matches Pan Docs (combined d-pad bits read as pressed together). Seen red before the scripts (`--input cannot read .../checks/tobu-dashdiag-up-left-control.input`); deliberately wrong input: a control-input run compared against itself gives `identical`, so the differ guard exits 1. Green: probe diffs ctl/dash up-left 1845px, up-right 1845px, down-left 411px, down-right 260px; acceptance log `m7: move ok` + `m7: dash-cardinal ok` + `m7: dash-diagonal ok` + `m7: ok`; `tobu_dashdiag` 1 passed (92.75s).

- **m7-high-score** (M7-high-score): `./checks/acceptance-m7.sh` plus `cargo test -q -p opengb --test tobu_highscore` — replaces the size-only `.sav` leg with a two-run deterministic `--input` persistence leg on one ROM copy (headless end-of-run `.sav` write, M5): committed `checks/tobu-highscore.input` enters gameplay (Start `0x08` at 1912/2032) and completes level 1 (addScore writes the cart-RAM score table only on `INGAME_COMPLETED`); run 1 (6200 frames) must leave a `.sav` differing from a fresh-run `.sav` (score entry elapsed 24, score 96 in bytes 0,1) and a winscreen capture differing from a fresh title capture; run 2 replays the same script from that `.sav` and must reach the winscreen again and leave a `.sav` with a second score-table entry in bytes 2,3 (`[24, 96, 24, 96, 0, 0]`), proving the score survived the quit/restart. The title screen never renders the score table (verified at frames 1916–5000, saved vs fresh identical), so run 2 is judged on the winscreen plus the second table entry via independent `checks/png.py`; prints `m7: high-score ok` before `m7: ok`. No emulator change was needed: `--input`, `battery.rs` load/save and `term.rs` were already correct (WRAM probing in a scratch copy only located game state; the committed script is a fixed replay). Seen red before the script (`--input cannot read .../checks/tobu-highscore.input`); deliberately wrong input: a 120-frame no-input script leaves a `.sav` identical to fresh, so the differ guard exits 1. Green: acceptance log `m7: move ok` + `m7: dash-cardinal ok` + `m7: dash-diagonal ok` + `m7: high-score ok` + `m7: ok` (33s); `tobu_highscore` 1 passed (release 7.5s, debug 67s).
- **m8-renegade-play** (M8): `./checks/acceptance-m8.sh` plus `cargo test -q -p opengb --test renegade_play` — keeps the `--info` and 600-frame `down2` title legs and replaces the sleep-based terminal leg (Enter+Right left the screen unchanged) and the size-only `.sav` leg with deterministic `--input` legs: `checks/renegade-move-{none,left,right}.input` enter gameplay with Start `0x08` at frames 100 and 600, diverge at 700 (none/Left `0x20`/Right `0x10` held through 900); a repeated control run must be `identical` and every direction must differ from the control and from each other via independent `checks/png.py` (prints `m8: move ok`). A 6000-frame entry run writes score bytes into an 8192-byte `.sav` differing from a fresh-init `.sav`, and `checks/renegade-menu.input` (one Start at 100) at 900 frames differs between fresh and scored `.sav` (the menu draws the stored score, prints `m8: save ok`). No emulator change was needed. Seen red before the scripts (`--input cannot read .../checks/renegade-move-none.input`); deliberately wrong input: a control script compared against itself gives `identical`, so the differ guard exits 1. Green: probe diffs ctl/left 570px, ctl/right 561px, fresh vs saved menu 188px; acceptance log `m8: move ok` + `m8: save ok` + `m8: ok`; `renegade_play` 1 passed (35.54s debug).
- **pause-100x40-long-title** (M6a): `cargo test -q -p opengb --test pause` plus `cargo build --release -p opengb && printf '%s\n' 'wait RENEGADE' 'sleep 2' 'key p' 'sleep 1' 'screen /tmp/opencode/ux-pause.txt' 'key q' 'ended' | /home/openloop/.local/bin/openloop play --size 100x40 -- ./target/release/opengb test-roms/RenegadeRush.gb && grep -q 'PAUSED' /tmp/opencode/ux-pause.txt` — at 100x40 the status line fits the 12-char RENEGADERUSH title, every key, and the full `PAUSED` (single-space separators; `PAUSED` leads the line when a narrower window still cannot hold both). Seen red before the change: the new test failed with the status ending `... p: pause  PAU` (103 cells) and green after (4 pause tests passed; play 7 steps passed, capture line 37 ends `... p: pause PAUSED`).
- **version-bump** (M9): `cargo test -q -p opengb --test version_bump` — `--version` prints exactly `opengb 0.2.0` (the minor bump from 0.1.0). Seen red before the `Cargo.toml` bump (`left: "opengb 0.1.0"`, 1 failed) and green after (1 passed); `./checks/acceptance-m10.sh` re-proves it from a fresh clone.
- **tobu-input-timing** (M7): `cargo test -q -p opengb --test tobu_input_timing` (plus the PLAN check: `cargo build --release -p opengb`, scratch ROM copy in `/tmp/opencode/fx-tobu` with `.sav` removed before each leg, `! cmp -s` on both pairs) — pins that input takes effect as soon as the game polls: `enterLogos` never polls the joypad and the first poll is `enterIntro`'s `CLICKED(J_START)` at frame 709 (wiki: Tobu Tobu Girl, verified from game source), so `checks/tobu-input-intro.input` (Start `0x0008` 400–750) must differ from no-input at 1000 frames and `checks/tobu-input-title.input` (Start `0x0008` 1600–1700) must differ from no-input at 2000 frames, judged by independent `checks/png.py`. No emulator change: release probe gives `DIFF 20459 pixels` (intro) and `DIFF 13569 pixels` (title). Seen red on a deliberately wrong input (intro release at 700, before the first poll: `identical`, 1 failed, rc 101) and green after restoring 750 (1 passed).
- **rr-terminal-enter-start** (M8): `cargo build --release -p opengb && rm -f /tmp/opencode/rr-fix-a.txt /tmp/opencode/rr-fix-b.txt && (printf '%s\n' 'wait 10s RUSH' 'sleep 12' 'screen /tmp/opencode/rr-fix-a.txt' 'key x' 'sleep 2' 'key Enter' 'sleep 2' 'screen /tmp/opencode/rr-fix-b.txt' 'key Escape' 'ended 6s 0' | timeout 120 /home/openloop/.local/bin/openloop play --size 100x40 -- ./target/release/opengb test-roms/RenegadeRush.gb) && ! cmp -s /tmp/opencode/rr-fix-a.txt /tmp/opencode/rr-fix-b.txt` — pins that `key Enter` (Start) in the terminal frontend changes Renegade Rush's title screen as it already does headless (GOAL outcome 4); `key Return` is delivered as literal letters R-e-t-u-r-n, none mapped. No emulator change. Seen fail on the deliberately wrong `key Return` input (`play: 10 steps passed` but captures IDENTICAL, so `! cmp -s` fails) and green with `key Enter` (`play: 10 steps passed`, captures differ).
- **save-state** (M1a): `cargo test -q -p opengb --test save_state` — headless `--save-state FILE` / `--load-state FILE`: a 300-frame tobu run's state loaded in a second process must continue to the same `--screenshot` (byte-identical PNGs), the same `--dump-state` report and the same `.sav` cartridge RAM as one 600-frame run (GOAL outcome 1, compared run-to-run, no golden), and a state saved after load must be byte-identical to a whole 600-frame save. Seen red before the flags (`unknown flag --save-state`, 2 failed); the assertions discriminate: a 599-frame state file differs from the 600-frame one (byte 8375), and a truncated state file is refused with one line (`opengb: --load-state trunc.state: state file is cut off`, rc 1) as is another game's (`state is from another game`, rc 1).
- **g3-m1** (goal 3 M1): `./checks/g3-m1.sh` — headless state is exact for libbet and RenegadeRush (and the `--log` leg for tobu): a 300-frame `--save-state` run continued in a new process by `--load-state --frames 300` ends with the same `--screenshot`, the same `--dump-state` report and the same `--log` lines for frames 300–600 as one 600-frame run (GOAL outcome 1; compared run-to-run in one script, no golden; each leg in its own directory so no `.sav` leaks). The mechanism itself is pinned by `save-state` (M1a) on tobu; this bullet adds the libbet/RenegadeRush PNG+dump legs and the `--log` tail equality for all three. Seen red on deliberately wrong input: a truncated state file dies `state file is cut off` (rc 1), and a 299-frame split makes the `--log` tail comparison fail; both abort the script rc 1.
- **g3-m2** (goal 3 M2): `./checks/g3-m2.sh` — live F5/F9 in the terminal on libbet (its title static from ~f110, Start-responsive ~9 s in, m10_local's timing): `key F5` at the title makes the status line say `STATE SAVED` (waited for, then grepped), writes `<ROM>.state` beside the ROM (`libbet.state`, `OGBS` magic) and leaves the picture unchanged at the save moment (`head -72` captures cmp-equal); `key Enter` plays on and the picture differs from the save moment (the comparisons are not vacuous); quit, relaunch, `key F9` says `STATE LOADED` and the picture is the save moment's again (exact return after a restart); a folder without a state says `NO STATE` and the game goes on; `--help` and the status line list `F5`, `F9` and `p`. Seen red before the feature (`play: step 5 (wait STATE SAVED) failed: not on screen after 10s`, rc 1); green: 3 play legs pass (11+6+7 steps), `g3-m2: ok`, 23 s.
- **g3-m3** (goal 3 M3): `./checks/g3-m3.sh` (`headless` arg skips the terminal leg for CI) — bad states are refused politely (GOAL outcome 3): a state of another game (`state is from another game`), a cut-off file (`state file is cut off`), changed bytes (`state file is damaged (checksum mismatch)` — the format now carries a u32 payload length + u32 FNV-1a checksum, version 2) and a foreign format version (`state format version 999, this build writes 2`) each give exactly one stderr line, exit code 1 and no panic (`--load-state`); the control leg loads an untouched state rc 0, proving the refusals discriminate; in-game, terminal `F9` on a changed-bytes state says `STATE REFUSED: … damaged` and the game simply goes on — the picture rows stand still (libbet's static title, so a half-loaded machine would move them) and `q` exits. `Gb::load_state` is atomic: a refused load re-applies the pre-load moment (`opengb/tests/m3_bad_states.rs` `no_half_load_after_refused_load`, byte-compares `save_state()` before/after). Seen red before the change (`changed bytes: exit code 0, want 1` on the old build; the two new tests failed: rc 0 and a half-loaded machine) and green after: 4 refusals + control + `play: 8 steps passed`, `g3-m3: ok`; `./verify.sh` green.
- **g3-m4a** (goal 3 M4a): `./checks/g3-m4a.sh` — colour games render in colour (GOAL outcome 4, first leg): `roms/cgb-acid2.gbc` ($0143=$C0, committed per GOAL with its MIT credit in `roms/LICENSES.md`) boots as CGB and the headless `--screenshot` is a 160x144 truecolour PNG (Pillow reads the mode independently, never opengb's encoder) pixel-identical in colour to the ROM's own `reference.png` (fetched per REFERENCES.md into the git-ignored `test-roms/`, sha1 `721ee8b6…` checked), judged by `checks/png.py cmp` — the picture is static once drawn, 300 frames = any later count. Unit legs (doc values, not this build's output): `gb-core/tests/cgb_boot.rs` (CGB boot A=$11/F=$80/… vs the grey DMG set), `cgb_palette.rs` (`expand5` = `(c<<3)|(c>>2)`, Pan Docs worked example), `cgb_stop.rs` (STOP pauses 2050 M-cycles then resumes — not HALT — and toggles double speed), `opengb/tests/m4_colour.rs` (IHDR colour type 2 for the colour game, 0 for the grey one). State format bumped to version 3 (VRAM/WRAM banks, CRAM, SPD, VDMA, half-cycle PPU counter join the payload); version-2 files are foreign versions, refused with the version line. Seen red before the change: the old build writes a greyscale PNG for the colour game (the script's Pillow leg fails) and cpu_instrs ($0143=$80, boots CGB) stalled at the STOP double-speed test until the STOP-is-not-HALT fix.
- **stateinfo** (goal-3 tool): `cargo build -q -p opengb && ./target/debug/opengb --headless --frames 10 --save-state /tmp/opencode/si1.state roms/tobu.gb && ./target/debug/opengb --headless --frames 20 --save-state /tmp/opencode/si2.state roms/tobu.gb && python3 tools/stateinfo/stateinfo.py /tmp/opencode/si1.state /tmp/opencode/si2.state | grep -q differ && python3 tools/stateinfo/stateinfo.py /tmp/opencode/si1.state /tmp/opencode/si1.state | grep -q identical` — `tools/stateinfo/stateinfo.py` decodes OGBS states (header: magic/version/payload length/FNV-1a verdict; tagged fields in gb-core write_state order) and compares two files field-by-field. The two legs discriminate: 10-vs-20-frame states must report a differing field (`differ: cpu.a: …`), a file against itself must report `identical` — a decoder that mis-synced the layout (it first did: WRAM is 8×0x1000, not 0x2000) fails the identical leg with `<trailing>` bytes. Seen red first: `tools/stateinfo/test_stateinfo.py` fails before the tool exists (`FAIL tool exists`, rc 1) and on the mis-sized WRAM (`FAIL no trailing bytes`). Ground-truth legs (cpu.rs:130-137 `a,f,b,c,d,e,h,l` order, cpu.rs:414 f low nibble always 0, cpu.rs:193-197 WriteInc value-before-delta) added after QA found 5 wrong register labels + swapped kind-7 fields: the test fails on the old tool (`FAIL cpu register order afbcdehl`, `FAIL cpu.f low nibble 0 cpu.f = 210 (0xD2)`, `FAIL WriteInc value before delta`) and passes on the fixed one.
- **g3-m4b** (goal 3 M4b): `./checks/g3-m4b.sh` — Blargg `interrupt_time.gb` passes at normal AND double speed (GOAL outcome 4, second leg). The ROM (fetched per REFERENCES.md, sha1 `bb081fc1…` checked) measures the timer/interrupt path at both speeds and checks its own output with `check_crc $C86CC74D`; its shell buffers the console text in WRAM and never uses the serial port, so `--serial` prints nothing (0 bytes, verified) — the pass is read back from the `--save-state` file written at the end of a 64-frame headless run, independently of the run's own output: the raw state bytes must contain the hardware's four lines (`interrupt time … 00 00 00 … 00 08 0D … 01 00 00 … 01 08 0D … Passed` — the `01` speed column, read from NR52 channel status, proves double speed really ran) and `tools/stateinfo` must show `cpu.a = 0` (tests_passed parks the CPU in post_exit with A=0; a failed run holds A=1). The KEY1 $80/STOP double-speed switch itself landed in M4a; this increment adds the minimal APU model in gb-core (NR52 power, channel-active bits, length counters — no synthesis) that gives the ROM its speed column, plus `cgb_apu_nr52.rs` and `cgb_double_speed_ppu.rs`. Seen red on deliberately wrong input: a 32-frame state (ROM unfinished) → `console does not show the hardware pass output` (the script's regex leg), rc 1; a wrong sha1 also aborts rc 1.
- **g3-m5** (goal 3 M5): `./checks/g3-m5.sh` — Geometrix plays in colour (GOAL outcome 5): `geometrix.gbc` (fetched per REFERENCES.md into the git-ignored `test-roms/`, sha1 `634abc5f…` checked; MBC5+RAM+BATTERY, $0143=$80 → boots CGB) boots, and its title and play screens carry the colours of the two upper pictures of `screenshots.png` (fetched per REFERENCES.md, sha1 `2045fe44…` checked; 660x596 sheet, upper two = the colour pictures): the headless `--screenshot` PNGs (Pillow reads both independently, never opengb's encoder) are compared against the sheet's top-left/top-right 320x288 pictures by 5-bits/channel palette — every our-colour must appear in the reference (ours-only=0), at most 2 reference colours may be missing, shared ≥15 (a grey screen fails: shared=3). Controls per the readme: arrows move the cursor (`--input` BTN_RIGHT changes the picture ≥50 px), X swaps (BTN_A ≥50 px), B rotates (BTN_B ≥50 px — 258 px measured), Enter pauses (BTN_START ≥1000 px); with the game running `--dump-state` shows the PC in game code ($1D9C) and not halted — on the title the game legitimately waits in its own HALT power-save loop (pc=$007B: the HALT at $007A closes the game's flag-wait stub at $0078, disassembly-verified), so the PC leg applies Start. Seen red on the pre-M4a build (worktree at b7a5d2d, greyscale render): `title shows colours the reference does not: [(21, 21, 21)]`, shared=3, rc 1; green on the current build in ~1 s.
