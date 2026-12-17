# NOTES.md

- [checks] dmg-acid2's README states no frame count N (PLAN assumed one) — m3.sh uses
  --frames 600 (~10 s, picture is static once drawn); tune in M3 if needed. ROM result
  strings are ground truth via `strings`: cpu_instrs ends "Passed all tests", the
  individuals and instr_timing end "Passed"; gameboy-doctor is pure Python (clone only,
  truth logs in-repo, `gameboy-doctor LOG cpu_instrs N`), and the 11 individual ROM
  filenames contain spaces/commas — fetch-test-roms.sh holds their percent-encoded URLs.
- Evidence (all run 2026-12-17): `./checks/fetch-test-roms.sh --check` →
  "test-roms: all 14 files present and sha1-verified" (rc 0); corrupted
  instr_timing.gb → "SHA1 MISMATCH instr_timing/instr_timing.gb (want f740e20f…, got
  d596aa40…)" rc 1, re-fetch restored rc 0; `python3 checks/test_png.py` → "Ran 7 tests
  … OK" (seen red: 6 failures against a stub printing "blank" for everything);
  `./checks/m1.sh` → "m1: no Cargo.toml" rc 1 (correct — M1 not met yet); increment
  check → "checks-ready"; `./verify.sh` → "verify.sh: no Cargo.toml yet — nothing to
  check." (green).
- CI for outcomes 1–3/5 is deferred to the [devops] item (PLAN puts the pipeline there;
  m9.sh already asserts ci.yml runs it); no .github/workflows yet, so none added here.
- [qa] reopened "[checks] Build one check script per ACCEPTANCE.md milestone — `checks/m1.sh … checks/m9.sh`": GOAL NOT MET (m4/m8): m4.sh saves $EVID/m4.png but never compares or judges it — no `png.py cmp` vs test-roms/reference-dmg.png, no `look`; a gb-cli drawing garbage/blank behind a "DMG-ACID2" status line and exiting cleanly passes, so m4 exits 0 when M4 ("screen step vs reference", half-block picture) is not met; m8.sh likewise saves m8.png unjudged. Prove it by adding `python3 checks/png.py cmp "$EVID/m4.png" test-roms/reference-dmg.png` (or `openloop look $EVID/m4.png --ref test-roms/reference-dmg.png`) to m4.sh. | GOAL NOT MET (m9): m9.sh builds the fresh clone into /tmp/opencode/fresh/target but then checks `target/debug/gb-cli` (local path) — in a clean checkout where M9 is met it exits 1 (false negative, violates "exactly when met"); NOTES' "m9.sh already asserts ci.yml runs it [outcomes 1–3/5]" is false — it only greps fetch-test-roms/clippy/fmt, never the outcome runs GOAL "Done means" requires in CI. | ALSO: fetch-test-roms.sh header says dmg-acid2/libbet are "committed under roms/" — no roms/ exists (git ls-files has none), yet m2/m3/m8/m9 read roms/dmg-acid2.gb and roms/libbet.gb and nothing in the increment fetches them.
- [checks QA fixes] roms/ now real: dmg-acid2.gb e04b6f1b754fca299bea97fc54d00763a6f6b3ef and
  libbet.gb bc173e97e0f9509051de84b33b0ce9ee3184e04e downloaded and sha1-verified against
  REFERENCES.md, committed with roms/LICENSES.md; m9.sh checks /tmp/opencode/fresh/target/debug/gb-cli
  (not the local target/) and greps ci.yml for the outcome runs (cpu_instrs, instr_timing,
  reference-dmg, --info); m4.sh judges its capture: top 72 rows vs reference-dmg.png through
  lookgate (strict X==Y); m8.sh judges with lookshape (160x144 frame + shape >=64 rows).
  Red/green seen: lookgate 23040/23040 rc0, 1-cell mutation 23038 rc1, all-blocks 55.8% rc1,
  blank capture look rc1; lookshape green on tall shapes, red on small/no/wrong-size frames and
  on stubs; test_lookgate 8 OK, test_lookshape 6 OK (red on stubs first), test_png 7 OK;
  `./checks/fetch-test-roms.sh --check` → "all 14 files present and sha1-verified"; m1 rc1
  "no Cargo.toml"; m4/m8 rc1 "gb-cli does not build"; increment check → checks-ready; verify.sh green.
- Dead end: the Libbet gif (REFERENCES.md) cannot be a pixel reference — `openloop look`'s
  lit/unlit compare returned 0% even for a capture encoded from its own floor frame 579 and
  45-60% for title/all-blocks, so no threshold separates right from wrong there; gif row and
  gif2png.py removed, m8 judges structurally instead.
- [qa] ./verify.sh → "verify.sh: no Cargo.toml yet — nothing to check." rc0; ./checks/fetch-test-roms.sh --check → "all 14 files present and sha1-verified" rc0, corrupted instr_timing.gb → "SHA1 MISMATCH" rc1, download-mode re-fetch restored rc0. | python3 checks/test_png.py → Ran 7 OK; test_lookgate.py → Ran 8 OK; test_lookshape.py → Ran 6 OK; increment check → "checks-ready" (9 executable m*.sh). | ./checks/m1.sh → rc1 "m1: no Cargo.toml"; m4/m8 → rc1 "gb-cli does not build"; m2/m3/m5/m6/m7 rc101, m9 rc1 — all fail correctly while unmet; roms/ sha1s match REFERENCES.md, committed with LICENSES.md, no gif tracked. | Live strictness probe: real `openloop look reference-dmg.png --ref …` → lookgate rc0 (23040/23040), 1-pixel mutation → rc1 — m4's prior unjudged-capture hole is fixed; m8 judges via lookshape (160x144 + >=64-row shape); m9 uses /tmp/opencode/fresh/target/debug/gb-cli and greps ci.yml for cpu_instrs/instr_timing/reference-dmg/--info. No emulator features exist yet (no Cargo.toml), so nothing user-facing to drive; NOTE: NOTES' "23038" mutation figure differs from my 23039 probe — bookkeeping only, same behavior.
- M1 done: workspace gb-core+gb-cli builds; `gb-core/src/cartridge.rs` header parse (title incl.
  $0143 colour-flag case, type, sizes, $014D checksum) — TDD: 6 integration tests red on the stub
  (`cargo test -p gb-core --test cartridge` → "5 failed … left: TooSmall right: Unsupported(5)"),
  green after impl ("6 passed; 0 failed"); red-on-wrong-input seen via GB_TEST_ROM on a corrupted
  acid2 copy ("4 passed; 2 failed"). Gotchas: m1.sh greps the literal word `unsafe` in gb-core/src
  (doc comments must avoid it); cargo 1.100's unused_dependencies lint → gb-cli's gb-core dep wired
  at M2. Evidence: `./verify.sh` → "verify.sh: all checks passed."; `./checks/m1.sh` → "m1: ok";
  ci.yml parses. Minimal ci.yml (build/test/clippy/fmt) added per GOAL "Done means"; outcomes
  1–3/5 runs + release.yml stay with [devops]/M9 as before.
- [qa] QA-PASS — M1 (workspace builds clean; gb-core pure/no unsafe) verified as claimed. | ./verify.sh → "verify.sh: all checks passed." rc0 (build/test/clippy -D warnings/fmt all green); ./checks/m1.sh → "m1: ok" rc0; cargo test -p gb-core --test cartridge → "6 passed; 0 failed". | Independent python header dump matches tests: dmg-acid2 DMG-ACID2 type $00 32KB chk $9F valid; libbet LIBBET ($0143=$80) chk $E4 valid; red-probe GB_TEST_ROM=corrupted copy → "4 passed; 2 failed" as NOTES claims; 0 `unsafe` in gb-core/gb-cli, gb-core has no deps/I-O; ci.yml parses; working tree clean; `cargo run -p gb-cli` prints honest stub line. No user-facing features claimed by M1 (play/--info/headless are M2+); M2–M9 milestones unmet, as expected at this increment.
- M3a done: whole stack wired — gb-cli parses --headless/--frames/--screenshot and drives gb.rs
  (post-boot regs → step(70224)/frame → PNG) over a full LR35902 cpu.rs (+alu/shifts submodules),
  mmu.rs (RomOnly map, DIV tick, IF/IE, joypad $FF00 reads no-buttons) and a LY-tracking ppu.rs
  stub (blank frame until M3b, allowed at M3a). TDD red first: stack.rs (no `gb` module → E0432)
  and cli.rs (3 value failures vs the stub); green after impl, and the red→green pass caught a
  real bug — the LD r,n family (0x06–0x3E) was missing from the dispatch. IF=$FF0F but IE=$FFFF
  (checked in .git/openloop-ref/Power_Up_Sequence.html). Gotcha: png 0.17.16 is Encoder/Writer
  (write_header → write_image_data → finish), not PngEncoder/write_image.
- Evidence: `./verify.sh` → "verify.sh: all checks passed." | item check
  `cargo run -q -p gb-cli -- --headless --frames 3 --screenshot /tmp/opencode/m3a.png
  roms/dmg-acid2.gb && test -s /tmp/opencode/m3a.png` → rc=0; Pillow readback → "dims (160, 144) L";
  png.py → "blank" (allowed at M3a). Negative controls seen: truncated ROM → "gb-cli: not a
  supported cartridge (...): TooSmall" rc=1; 16×16 PNG → Pillow AssertionError (16, 16).
- Dead ends/next: CPU cycle counts are best-effort from memory — M6's instr_timing pins them;
  no CI addition here (GOAL's outcome runs need M3/M5/M6, which don't exist yet; ci.yml's
  build/test/clippy/fmt already runs the new tests via cargo test).
- [qa] QA-PASS M3a (wire whole stack end to end) — claims match real output. | ./verify.sh → "verify.sh: all checks passed." rc0; cargo test --workspace: cartridge 6, stack 5, cli 3 passed, 0 failed (clippy -D warnings, fmt green). | Item check `cargo run -q -p gb-cli -- --headless --frames 3 --screenshot /tmp/opencode/m3a.png roms/dmg-acid2.gb && test -s …` → rc0; Pillow: dims (160,144) L; checks/png.py → "blank" (allowed at M3a, PPU is an LY stub per commit/DIRECTION). | GOAL error paths exercised with the real binary: missing file, 3-byte truncation ("TooSmall"), synthetic type-$05 ("Unsupported(5)"), no ROM, unknown flag, directory → each one line on stderr, rc1, no panic; post-boot regs (A=$01 F=$B0…PC=$0100, IF=$E1 IE=$00) match stack.rs test; working tree clean. | ACCEPTANCE: M1 met; M2 (--info) and M3 (reference compare) not met — not claimed by this increment; M4–M9 untouched, as the ladder intends. No TUI/timing changes this increment, so no play/flicker scenarios apply.
- [devops] done: CI + release pipeline + release plumbing. ci.yml (push + PR) now runs
  ./verify.sh with a cargo build cache (registry/git/target keyed on Cargo.lock, restore-keys
  per os) — the four cargo steps it replaces are exactly verify.sh's, all green locally.
  release.yml added: on a pushed v* tag it (1) checks the tag against the root Cargo.toml
  version, (2) builds --release -p gb-cli (linux x86_64), (3) extracts the CHANGELOG.md
  "## <version>" section, (4) publishes with gh release create --notes-file (permissions:
  contents: write). README.md: install from Releases (gb-cli-linux-x86_64) or from source
  (cargo build --release), headless run + error paths — only flags that exist today
  (--headless/--frames/--screenshot; no --info/keys/terminal mode yet, M2/M4). CHANGELOG.md
  created with the 0.1.0 section, heading "## 0.1.0" matching both the release-prep grep and
  the workflow's awk. Version single-sourced: root Cargo.toml [workspace.package] 0.1.0,
  members version.workspace = true. actionlint is not installed here, so the YAML check is
  python3 yaml.safe_load over both workflow files. The gh release create step cannot be run
  locally (no tag/release — a person's action); its inputs were simulated instead: tag check
  OK for v0.1.0, v9.9.9 rejected against the manifest, notes extracted non-empty, release
  binary built (target/release/gb-cli, 625832 bytes).
- Evidence: ./verify.sh → "verify.sh: all checks passed." rc0 (14 tests: 6 cartridge, 5 stack,
  3 cli). python yaml → "parsed: ['.github/workflows/ci.yml', '.github/workflows/release.yml']".
  release-sim: "tag check OK: TAG=v0.1.0 VERSION=0.1.0", "negative control OK: v9.9.9 would be
  rejected (manifest says v0.1.0)", release build "Finished `release` profile [optimized] in
  2.40s", awk notes = the full ## 0.1.0 section. Fresh clone per README, real output:
      clone dir: /tmp/opencode/fresh-clone.9eWD
      --- README: cargo build --release ---
         Compiling png v0.17.16
         Compiling gb-cli v0.1.0 (/tmp/opencode/fresh-clone.9eWD/repo/gb-cli)
          Finished `release` profile [optimized] target(s) in 2.31s
      --- README run: gb-cli --headless --frames 60 --screenshot out.png roms/dmg-acid2.gb ---
      run rc=0
      -rw-rw-r-- 1 openloop openloop 621 Dec 17 22:34 out.png
      PNG: (160, 144) L
      --- README error paths (one line, exit 1) ---
      gb-cli: cannot read roms/nope.gb: No such file or directory (os error 2)
      missing rc=1
      gb-cli: not a supported cartridge (tiny.gb): TooSmall
      too-small rc=1
      gb-cli: terminal mode arrives at M4; for now pass --headless
      no-headless rc=1
- Suggested tag: v0.1.0 (tag matches the manifest version; the CHANGELOG 0.1.0 section is the
  release notes). PLAN's ruling "a local build with the manifest's version prints it": gb-cli
  has no --version flag today and source changes are out of scope for this item — the manifest
  version prints via the sed/cargo lines above; a --version flag can ride a later CLI item.
- [qa] QA-PASS [devops] CI + release pipeline — all claims reproduce; no code/TUI/timing changed (diff = 2 workflows + README + CHANGELOG + NOTES). | ./verify.sh → "verify.sh: all checks passed." rc0; cargo test: 6 cartridge + 5 stack + 3 cli = 14, 0 failed — as claimed. | PLAN item check (fresh clone + cargo build + yaml parse + v* grep) → "Compiling gb-cli v0.1.0 / pipeline-ok" rc0; yaml: ci.yml on push+pull_request runs ./verify.sh, cache key hashFiles('**/Cargo.lock') + per-os restore-keys; release.yml on push tags v*, permissions contents: write, gh release create --notes-file step present (publish itself is a person's action per DIRECTION ruling). | Release sim: tag check v0.1.0 → "TAG=v0.1.0 VERSION=0.1.0" rc0, v9.9.9 → "does not match manifest version v0.1.0" rc1; awk notes for 0.1.0 = 14 lines starting "## 0.1.0", empty for 9.9.9 → test -s rc1; cargo build --release -p gb-cli → target/release/gb-cli 625832 bytes (exact match to NOTES); version single-sourced (root 0.1.0, members version.workspace=true, cargo pkgid v0.1.0). | Fresh clone per README: cargo build --release → "Finished release in 2.29s"; --headless --frames 60 --screenshot out.png roms/dmg-acid2.gb → rc0, 621-byte PNG (160,144) L; error paths reproduce verbatim (missing "cannot read roms/nope.gb…" rc1, tiny "TooSmall" rc1, no --headless "terminal mode arrives at M4; for now pass --headless" rc1, --info "unknown flag --info" rc1 — M2 pending, README says so); frames default 1 confirmed in source. | ACCEPTANCE: M1 met by real output; M9 met only in the DIRECTION-ruling local sense (workflow exists/parses/declares v* trigger, fresh clone builds, manifest version prints via cargo/sed — no --version flag yet, disclosed); checks/m9.sh red at "ci.yml does not download test ROMs" as expected — outcomes 1–3/5 CI steps parked until the emulator works and not claimed by this increment; M2–M8 unmet/unclaimed.
- M2 done (red→green): new gb-cli/tests/info.rs failed first on the old binary ("unknown flag --info", 3 failures), then `cargo test -p gb-cli --test info` → "test result: ok. 6 passed; 0 failed" after `--info` landed in main.rs (one line per field; type mapped in the CLI, gb-core untouched). Check can fail: deliberately wrong type "ROM-ONLY" → 2 test failures, reverted. Real output: `cargo run -q -p gb-cli -- --info roms/dmg-acid2.gb` → "title: DMG-ACID2 / type: ROM ONLY / rom: 32 KiB / ram: 0 KiB / checksum: ok" rc0; libbet → LIBBET/ROM ONLY rc0; test-roms/cpu_instrs → CPU_INSTRS/MBC1/64 KiB rc0; /nope.gb → "gb-cli: cannot read /nope.gb: No such file or directory (os error 2)" rc1; `./checks/m2.sh` → "m2: ok" rc0; `./verify.sh` → "verify.sh: all checks passed." rc0. GOAL's CI outcome 5 (--info in CI) not added: DIRECTION parks CI outcome runs at M9 until the emulator works.
- [qa] QA-PASS M2 (Info mode reads cartridges) — all NOTES/commit claims reproduce; tree clean. | ./verify.sh → "verify.sh: all checks passed." rc0; cargo test -p gb-cli --test info → 6 passed, 0 failed (expected values dumped independently from header bytes, not from the binary's own output). | ./checks/m2.sh → "m2: ok" rc0. Real flags: --info roms/dmg-acid2.gb → "title: DMG-ACID2 / type: ROM ONLY / rom: 32 KiB / ram: 0 KiB / checksum: ok" rc0; libbet.gb → LIBBET/ROM ONLY rc0 ($0143=$80 colour-flag case: title read $0134–$0142); test-roms/cpu_instrs → CPU_INSTRS/MBC1/64 KiB rc0 (file is 65536 B, type $01) — my independent python dump of $0134–$014D (title, type, sizes, checksum x=x-b-1) matches all three, checksums ok. | Error paths run directly: /nope.gb → "cannot read … (os error 2)" rc1; 100-byte file → "not a supported cartridge …: TooSmall" rc1; type $08 → "Unsupported(8)" rc1; no ROM arg → "no ROM given" rc1; one line each, no panic — GOAL success criterion 5 and ACCEPTANCE M2 met by real output (M1 also met; M3+ not claimed and still red per DIRECTION). No TUI/input/timing change (diff = main.rs + tests/info.rs + docs), so no play/flicker scenarios apply.
- M3b done (red→green): PPU now draws dmg-acid2's real picture. Key fix beyond the
  line renderer: render each scanline at the line's END (dmg-acid2 rewrites LCDC/WX/SCX
  per line via LYC interrupts — fetched its src/dmg-acid2.asm to confirm), plus three
  CPU/console bugs found en route: halted CPU never woke for interrupts, interrupt
  service didn't push PC+F, RETI popped in the wrong order / didn't re-enable IME
  (Pan Docs: RETI = "same as ei immediately followed by ret"). TDD: gb-core/tests/
  ppu_line.rs (3 tests) + gb-cli/tests/ppu_reference.rs seen red first; RETI-order
  test re-verified red on the buggy pop order ("RETI must resume main after the HALT",
  left: 0) and green after. Real output: `cargo run -q -p gb-cli -- --headless --frames
  60 --screenshot /tmp/opencode/m3b.png roms/dmg-acid2.gb` → notblank 160x144 4 colors,
  item check rc0; 600-frame screenshot `png.py cmp` vs test-roms/reference-dmg.png →
  "identical"; negative control: 1-pixel-corrupted reference → "DIFF 1 pixel" test FAILS,
  restored → passes; `./verify.sh` → "verify.sh: all checks passed." rc0.
- [qa] QA-PASS M3b: all claims reproduce; goal met by observed output, not just tests. | ./verify.sh → "verify.sh: all checks passed." rc0; item check (60-frame screenshot + `! png.py | grep -q blank`) → "notblank 160x144 4 colors" rc0; 600-frame run vs test-roms/reference-dmg.png → png.py cmp "identical" and `openloop look --ref` 23040/23040 (100.0%), image viewed: "HELLO WORLD!" + smiley + credit line present in both, four shades, no blank/stripes. | Negative control reproduced independently: 1-pixel-corrupted copy of reference → "DIFF 1 pixel"; test counts as claimed: ppu_line 3 passed, cpu_regmove 2 passed, ppu_reference 1 passed; tree clean. | ACCEPTANCE: M1 met (verify green), M3 met by real output (pixel-identical final picture); M2 met from prior increment; M4–M9 unmet/unclaimed. Note: PNG sha256 of my screenshot differs from the reference file by encoding metadata only (pixel compare is authoritative; look reports full agreement). No CLI/TUI/key/timing surface changed (gb-cli/src untouched), so no play/flicker scenarios apply.
- M4 done (red→green): terminal UI in gb-cli/src/term.rs (lib half added): 72 half-block
  rows (▀ top / ▄ bottom / █ both / space when both white — lit = not white, the rule look's
  ttyFrame decodes by) with truecolor greys, status line (title + keys), raw mode + alternate
  screen left as found even on panic, 59.7fps pacing, arrows/X/Z/Enter/Backspace with a 250ms
  hold-then-release (no terminal reports key release; held keys repeat, refreshing the hold);
  mmu.rs gains BTN_* + set_buttons ($FF00 per Pan Docs Joypad Input: $10→buttons, $20→d-pad,
  pressed = 0). Real output: `./checks/m4.sh` → "play: 2 steps passed / play: 9 steps passed /
  lookgate: ok (23040 of 23040 agree, 100.0%) / m4: ok" rc0; `./verify.sh` → "verify.sh: all
  checks passed." rc0; flicker: raw pty capture has 1 clear-screen + 1 alt-screen entry.
  Learned/dead ends: tmux capture trims trailing spaces — first run decoded 148×142 and
  lookgate was 89.4%; fix = pad every line to 160 cells with NBSPs (invisible, decode unlit);
  reference-dmg.png is 2-bit grayscale; a corruption not crossing the white boundary is
  invisible to lit/unlit by design (first corrupt attempt passed — had to flip white→black);
  negative controls: corrupted reference → term_render red (mismatch 1), A/B swapped in
  read_joypad → joypad red ("left: 6, right: 5"), pre-M4 stub → term_mode red (exit 1).
- [qa] QA-PASS M4 (Terminal shows the game): all NOTES/commit claims reproduce; goal met by observed terminal behaviour. | ./verify.sh → "verify.sh: all checks passed." rc0; ./checks/m4.sh → "play: 2 steps passed / play: 9 steps passed / lookgate: ok (23040 of 23040 agree, 100.0%) / m4: ok" rc0 — exact claimed output. | My own play runs: 160x80 launch + Right/Left/Up/Down/x/z/Enter/BSpace + screen + Escape → "12 steps passed" rc0 (shell answers after exit); `q` quit → "3 steps passed"; 100x40 → waits for and passes on the one-line message naming 160x73. Saved capture vs reference-dmg.png: look 23040/23040 (100.0%) and image viewed: full acid2 picture (top text, smiley, credit line), no stripes/garbage/blank, no row drift; status line shows "DMG-ACID2  arrows: d-pad  X: A  Z: B  Enter: Start  Backspace: Select  Esc/q: quit". | Flicker/pace on a clean unique raw capture (unique /tmp file, current binary): 1 clear-screen + 1 alt-screen entry total, redraw in place; 232 status lines in ~4.0 s ≈ 58–59.5 fps ≈ the claimed 59.7. | Notes: target/release/gb-cli is a stale pre-M4 build (prints the old stub) while target/debug and the cargo-run path M4 uses are current — build artefact only, not committed; my first flicker/pace probes had appended to pre-existing /tmp/opencode scratch and were redone with unique files. ACCEPTANCE: M1–M4 met by real output; M5–M9 unmet/unclaimed.
- [ux] M5-1217-2310 First real use (blind play; played before reading these notes): caveat — target/release/gb-cli is a stale pre-M4 artifact (refuses ROM runs; panics acid2 frame 200 twice, mmu.rs:74) while target/debug/cargo-run is current, so I played the current build; a fresh README build is unaffected — recorded, not filed.
- [ux] Steps (openloop play, real terminal, evidence .git/openloop-evidence/ux/M5-1217-2310-First-real-use-a-tester/): acid2 160x80 → picture runs at speed, status "DMG-ACID2  arrows: d-pad  X: A  Z: B  Enter: Start  Backspace: Select  Esc/q: quit"; Right/Up/x/z/Enter leave the picture unchanged (correct — dmg-acid2 reads no joypad); Esc and q each exit 0, shell answers; 100x40 → one line "gb-cli: terminal too small: needs 160x73, got 100x40"; headless 600f exit 0; picture rows vs test-roms/reference-dmg.png → look 23040/23040 (100.0%), no row drift, all rows 160 cells.
- [ux] libbet.gb 160x80 → launches, status "LIBBET", quits clean, but the screen stays pure white: no title, Right changes nothing (04/05 captures byte-identical, look: not a block capture) — the only real game the goal names is unplayable today.
- [ux] Verdicts: M2 met (--info DMG-ACID2 and LIBBET → ROM ONLY, 32 KiB, checksum ok, exit 0; missing file → one line, exit 1, no panic); M3 met (100% vs reference, headless clean); M4 met (picture + status line, Esc/q quit, too-small message); M1 cannot tell (verify.sh not rerun); M8 not met (libbet white screen).
- [ux] Gaps ranked: 1) libbet white screen — later: M8a (the increment's own play is acid2, which passes; M8 is the unchecked MVP rung, so no fix item); 2) `gb-cli --help` → "unknown flag --help" exit 1 — discoverability rests entirely on README; no milestone promises a help flag, usage docs land at M9 — later: M9. No fix items filed: every closed milestone (M2/M3/M4) reproduced on the current build; PLAN.md unchanged.
- [qa] 1. ./verify.sh → "verify.sh: all checks passed." rc0 (M1). | 2. --info: DMG-ACID2 / LIBBET → ROM ONLY 32 KiB checksum ok rc0; CPU_INSTRS → MBC1 rc0; missing/too-small/unsupported-type → one line rc1, no panic (M2). | 3. headless 600f acid2 vs reference-dmg.png → look 23040/23040 (100.0%); image viewed: HELLO WORLD + smiley + credit line in both, four shades (M3). | 4. ./checks/m4.sh → "play: 2 / play: 9 steps passed / lookgate: ok (23040 of 23040, 100.0%) / m4: ok" rc0; my own play: keys Right/Up/Down/Left/x/z/Enter/BSpace + Esc → 12 steps, q → 3, 100x40 → too-small one-liner → 2 steps, shell answers after exit (M4). | 5. libbet play → 6 steps, pre/post-Right captures byte-identical blank (M8 white screen reproduced, correctly unclaimed, M8a later); raw capture: 1 clear-2J + 1 alt-screen, 239 status lines/~4s ≈ 59.7 fps. | 6. Note: pre-rebuild target/release/gb-cli was a stale pre-M2 stub (tester disclosed); README `cargo build --release` fixes it — build artefact only, tree clean.
- [m5a] M5a met: `./checks/fetch-test-roms.sh && cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed` → rc0 (serial bytes "01-special\n\n\nPassed\n"); ./verify.sh → "verify.sh: all checks passed."; cargo test --workspace green. Default headless frames 1→256 (01-special needs ~160; check command passes no --frames; terminal mode unaffected).
- [m5a] CPU bugs found by the ROM, each fixed test-first: CALL/call-cc pushed PC after the opcode fetch (return 2 bytes low — ring-buffer trace showed $C015 CALL returning $C016, then a $8140 NOP-sled departure); CP took Z from A==0 instead of A==operand; PUSH/POP AF used the SP pair index; RLCA/RRCA/RLA/RRA were missing entirely (catch-all NOPped them — Blargg's update_crc is `srl b; rr c; rr d; rra`, so every checksum test failed); RRC OR'd carry into bit 0 not bit 7.
- [m5a] DAA needed SameBoy's 16-bit intermediate (N=0: the >$9F test sees the unwrapped post-+6 value, carry from bit 8; N=1: the -6 is masked to 8 bits so its wrap never sets C, and a set C also subtracts $60; C is never cleared). Verified by brute-forcing all 4096 (A,flags) combos against the ROM's own expected CRC: only this variant reproduces stored $95607275 (= ~$6A9F8D8A); a near-miss that set C from a negative N=1 result failed the CRC.
- [qa] 1. ./verify.sh → "verify.sh: all checks passed." rc0 (M1). | 2. Item check: ./checks/fetch-test-roms.sh (sha1-verified) && cargo run -q -p gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb → serial stdout exactly "01-special\n\n\nPassed\n" (20 bytes, od/cat -A), grep -q Passed pipeline rc0 — M5a goal met by observed output. | 3. Default-frames change is real: --frames 1 → 0 serial bytes (no Passed); default 256 needed. cargo test --workspace → 0 failed everywhere; cargo test -p gb-cli --test serial → 1 passed (M5a's CPU fixes exercised by the passing ROM itself). | 4. No regression: ./checks/m3.sh → "identical" rc0 (acid2 headless vs reference unchanged by the CPU fixes). Terminal mode unaffected, exercised as a user: openloop play 160x80 acid2, keys Right/Up/x/z/Enter + q + ended → "9 steps passed" rc0, shell answers; saved capture head -72 vs reference-dmg.png → look 23040/23040 (100.0%), lookgate ok (my first uncropped look showed 97.3% — my artifact from including the status line, as m4.sh documents). | 5. ACCEPTANCE: M1–M4 met by real output; M5 touched (1 of 11 individuals + serial wire) but not met (M5b/M5 unclaimed); M6–M9 unmet/unclaimed. Bookkeeping notes: "22 suites" count and "seen red" process claims not independently verifiable from the single commit (0 failures confirmed); target/release/gb-cli still a stale pre-M4 artifact, disclosed by earlier [ux] pass, not claimed by this increment.
- [m5b] M5b met: item check → "test-roms: fetched and sha1-verified into test-roms/" + "all-11-individuals-passed" rc0 (evidence .git/openloop-evidence/all-11-individuals-passed.txt); `cargo test -p gb-cli --test individual` → "test result: ok. 11 passed; 0 failed" — seen red first (7 failed: 02/03/04/07/09/10/11, incl. alu.rs ADD-overflow panic); `./verify.sh` → "verify.sh: all checks passed."; `./checks/m3.sh` → "identical / m3: ok" (no PPU regression). Default headless frames 256→2048: 1024 finishes 10/11, 2048 all (11-op a,(hl) = 7.4M instrs, 3.3s debug).
- [m5b] CPU bugs the ROMs found, each fix confirmed by diffing tools/trace output against the gameboy-doctor reference logs (tests 02/03 now byte-identical, 161057/1066160 lines): SBC's `b + bin` u8 overflow panic; ADC dropped the a+b overflow carry (FF+01+0 left C=0); ADD SP,r8 took the high-byte carry from the unsigned low-byte add instead of sign-extension; LD HL,SP+r8 overwrote SP and took flags from the new SP; SWAP preserved C instead of clearing it; MBC1 banking was absent (all 11 individuals are type $01); interrupt service pushed PC+F — Pan Docs "Interrupts" says a regular call (PC only) and Blargg's ISR stubs are `INC A; RET`, so the 3-byte push made RET pop garbage and hung 02; RETI = RET+EI (no F pop); HALT wakes on IF&IE even with IME off (halt bug — 02 clears IF, arms the timer, HALTs); TIMA/TMA/TAC absent (02 waits for a real overflow to set IF bit 2). Reference-log quirks tools/trace mirrors: the line is logged BEFORE the interrupt check (an interrupted instruction still gets its line), an ISR's first instruction is never logged, nothing logs while halted.
- [m5b] ARCHITECTURE.md updated in this increment (gb.rs/mmu.rs lines): its "pushes PC+F; RETI pops both" contradicted Pan Docs + the reference trace; corrected to call-like PC-only push, RETI=RET+EI, halt-bug wake, timer overflow→IF. CI: ci.yml now runs checks/fetch-test-roms.sh before verify.sh so the individual tests actually run there (they skip without the ROMs); M9 extends to the other outcome runs. Dead end: first tracer attempt kept the old check-before-log order and diverged at every ISR entry — the reference's order (log, then check) was the fix.
