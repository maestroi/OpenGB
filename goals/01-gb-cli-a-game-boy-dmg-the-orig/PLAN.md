# Plan archive (finished increments moved out of PLAN.md)

## Items

- [x] [checks] Build one check script per ACCEPTANCE.md milestone — `checks/m1.sh … checks/m9.sh`
  plus a sha1-verified downloader `checks/fetch-test-roms.sh` (into git-ignored `test-roms/`, added
  to .gitignore) and a small PNG helper `checks/png.py`; each `mN.sh` runs its milestone's
  acceptance check and exits 0 exactly when that milestone is met; nothing tests PLAN.md or the
  loop's own files (check: for f in checks/m?.sh; do test -x "$f" || exit 1; done && test
  "$(ls checks/m?.sh | wc -l)" = 9 && echo checks-ready)
- [x] M1 Workspace builds clean: cargo workspace with `gb-core` (pure, no I/O, no unsafe) and
  `gb-cli` exists and builds; the verify.sh gate passes (check: ./checks/m1.sh)
- [x] M3a Wire the whole stack end to end (the CLI is a stub today — it only prints
  "workspace skeleton"): `gb-cli/src/main.rs` parses `--headless`/`--frames`/`--screenshot`
  and drives `gb-core`'s `gb.rs` (`new`/`step`/`frame_buffer`) over `cpu.rs`/`mmu.rs`/`ppu.rs`
  from the post-boot state (PC=$0100), saving the 160×144 framebuffer as a PNG (the picture
  may still be blank) (check: cargo run -q -p gb-cli -- --headless --frames 3 --screenshot
  /tmp/opencode/m3a.png roms/dmg-acid2.gb && test -s /tmp/opencode/m3a.png)

## Items

- [x] [devops] CI and release pipeline near the start: `.github/workflows/ci.yml` on push + PR
  (build, tests, clippy, fmt) and `release.yml` that on a `v*` tag builds the linux x86_64 binary
  and publishes a GitHub Release with the CHANGELOG section as notes (the tag push itself is a
  person's action, never a check); a fresh clone builds; the version is single-sourced in the root
  Cargo.toml (check: rm -rf /tmp/opencode/fresh && git clone -q . /tmp/opencode/fresh && cargo
  build --manifest-path /tmp/opencode/fresh/Cargo.toml && python3 -c "import yaml,glob;
  fs=sorted(glob.glob('.github/workflows/*.yml')); assert fs, 'no workflows';
  [yaml.safe_load(open(f)) for f in fs]; print('parsed:', fs)" && grep -qE 'v\*|tags'
  .github/workflows/release.yml && echo pipeline-ok)
- [x] M2 Info mode reads cartridges: `--info ROM` prints the title ($0134–$0143, $00-padded,
  $0143 colour-flag case), the type by name, ROM/RAM sizes and header-checksum validity for
  dmg-acid2, cpu_instrs and libbet; a missing file, a file too small to be a cartridge, or an
  unsupported type each print one line and exit 1, never panic (check: ./checks/m2.sh)
- [x] M3b The PPU draws acid2's picture: real tiles and shades appear, not a blank frame (check:
  cargo run -q -p gb-cli -- --headless --frames 60 --screenshot /tmp/opencode/m3b.png
  roms/dmg-acid2.gb && ! python3 checks/png.py /tmp/opencode/m3b.png | grep -q "^blank")

## Items

- [x] M3 Headless screenshot matches reference: dmg-acid2's final picture (N per its README) is
  pixel-identical to `reference-dmg.png`, only shades #FFFFFF/#AAAAAA/#555555/#000000 (check:
  ./checks/m3.sh)
- [x] M4 Terminal shows the game: the 160×144 framebuffer drawn with half-block characters (2 GB
  rows per terminal row) plus a status line with the cartridge title and keys, at ~59.7 frames/s;
  arrows=Control Pad, X=A, Z=B, Enter=Start, Backspace=Select; Esc/q quits leaving the terminal as
  found; a terminal under 160×73 prints one line naming the size needed, no broken picture (check:
  ./checks/m4.sh)

## Items

- [x] [ux] First real use: a tester blind to the author's notes runs the real product like a user —
  `gb-cli roms/dmg-acid2.gb` in a real terminal at least 160×73, watches the picture run at speed,
  presses the keys, quits with Esc and q, tries a too-small terminal — and judges the experience a
  person expects from a terminal Game Boy, not only the milestone, then reports what is off (the
  play is the check)
- [x] M5a First individual CPU test passes (simplest ground truth first): `01-special` prints
  `Passed` over serial (if another individual needs fewer instructions, that one — the check is
  "the first individual test passes") (check: ./checks/fetch-test-roms.sh && cargo run -q -p
  gb-cli -- --headless --serial test-roms/cpu_instrs/individual/01-special.gb | grep -q Passed)

## Items

- [x] M5b All 11 individual CPU tests print `Passed` (check: ./checks/fetch-test-roms.sh && for f
  in test-roms/cpu_instrs/individual/*.gb; do cargo run -q -p gb-cli -- --headless --serial "$f" |
  grep -q Passed || exit 1; done && echo all-11-individuals-passed)
- [x] M5 CPU tests pass: `cpu_instrs.gb` — all 11 tests in one ROM, so MBC1 banking, interrupts and
  the serial protocol (char to SB $FF01, then $81 to SC $FF02) — prints each test's number and
  `ok` and ends reporting all passed (exact last line looked up by running it) (check:
  ./checks/m5.sh)

## Items

- [x] M6 Timing test passes: TIMA/TMA/TAC, and `instr_timing.gb` reports that it passed over
  serial (exact text looked up by running it) (check: ./checks/m6.sh)
- [x] M7a `--log FILE` writes Gameboy Doctor lines: one per executed instruction, before it runs,
  `A:.. F:.. B:.. C:.. D:.. E:.. H:.. L:.. SP:.. PC:.. PCMEM:..,..,..,..`, and LY reads $90 in log
  mode only (check: cargo run -q -p gb-cli -- --headless --log /tmp/opencode/m7a.log
  roms/dmg-acid2.gb && head -1 /tmp/opencode/m7a.log | grep -qE '^A:[0-9A-F]{2} F:[0-9A-F]{2}
  B:[0-9A-F]{2} C:[0-9A-F]{2} D:[0-9A-F]{2} E:[0-9A-F]{2} H:[0-9A-F]{2} L:[0-9A-F]{2}
  SP:[0-9A-F]{4} PC:[0-9A-F]{4} PCMEM:[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2},[0-9A-F]{2}')

## Items

- [x] M7 Logs match Gameboy Doctor: for every individual ROM, `--log` output is identical to
  `gameboy-doctor LOGFILE cpu_instrs N` (`openloop firstdiff` shows no difference);
  gameboy-doctor is cloned and built into git-ignored `test-roms/` (check: ./checks/m7.sh)
- [x] M8a Libbet boots to its start screens in the terminal — the copyright screen, then the
  title/instructions screen ("Libbet and the Magic Floor v0.08 … Direction: Roll … Start: play";
  v0.08 has no fancy title screen per its release notes; both seen in headless frames 300/600) —
  and not a white screen (check: printf 'wait LIBBET\nkey Escape\nended\n' | openloop play
  --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb && cargo test -q -p gb-core --test
  libbet_title) — openloop's wait is case-sensitive and the on-screen title is tile graphics, so
  the literal is LIBBET (the status line); the rendered content is pinned by libbet_title

## Items

- [x] M8 Libbet plays in terminal (MVP) — rework the MVP gate as a whole (the area already took
  several fixes: M8a's STAT mask, then this rung's literal/pace/roll-key fixes, and attempt 1 was
  rejected because its new libbet_play test passed on the pre-change code): module checks/m8.sh
  (+ gb-core/tests/libbet_play.rs as the headless proxy) must have Libbet play end to end —
  title screen, then the tutorial floor "Closet" with four-shade tiles; roll with arrows, jump
  with X + an arrow (an invalid-move no-op on the closet), buttons together work as on the real
  console, A+B+Select+Start during play resets to the title (openloop `--pace 0`: the default
  100 ms paces the four keys past the 250 ms hold so they never overlap), Esc quits clean;
  headless proxy: launch, jump on the tutorial floor, capture the screen, quit cleanly. m8.sh's
  two `wait Libbet` literals are red today (step 1 "not on screen after 10s", rc1): the on-screen
  title is tile graphics and only the status line carries ASCII (uppercase LIBBET), so the
  script's waits read LIBBET. Every test added must fail first on the pre-change tree; if the
  play behavior already exists, the gate script's own rc1→rc0 is the proof and no passing-first
  test ships (check: ./checks/m8.sh)

## Items

- [x] [ux] Second real use: a tester blind to the author's notes plays Libbet in the real terminal
  like a first-time person — title, tutorial floor, rolling, jumping, the reset combo — and judges
  whether it feels like the game its README describes, then reports (the play is the check)

## Items

- [x] M9 CI, release and README: ci.yml runs build/tests/clippy/fmt plus outcomes 1–3 and 5
  headless (test ROMs downloaded from their REFERENCES.md URLs); README covers install, keys,
  `--info`, the headless options and the supported cartridge types; the release stays a local
  proof (check: ./checks/m9.sh)

## Items

- [x] (T1) reproduce under a raw pty and fix it in the same increment (attempt 1 was
  rejected: it changed source — checks/t1_repro.py — with no test file added or changed, and
  NOTES carries no root-cause diagnosis, so the investigation rides in this first increment;
  a lone red reproduction cannot ship). Symptom: real terminals (kitty + iTerm, local, no
  SSH) garble Libbet — black bars across the copyright screen, smeared unreadable tile text,
  garbled bottom HUD/status during play — while headless `--screenshot` of the same moment is
  fine (probe 12:15: the colour-stripping openloop capture matches headless 23040/23040, the
  artefact is below glyph level — every existing terminal check is blind to it). Ship new
  gb-cli/tests/t1_term.rs, seen red first: drive gb-cli/src/term.rs against a raw pty at
  160×80 the way the reporter did (one key at a time with pauses: wait the status line, Enter
  to the floor), parse the stream in true VT order (SGR before glyph, CUP-tracked), rebuild
  the 160×144 shade image, compare against a headless `--screenshot` reference of the same
  frame (exact values per checks/png.py semantics, never our own capture); confirm the red
  with T1's symptom and record the first divergent cell and the red trace in NOTES (the trace
  the (T1) fix item below cites), then fix the root cause in term.rs — open candidates:
  per-cell colour state/order in `screen_text`'s SGR emission (it emits SGR only when the
  colour changes) or the ~24 KB/frame full-screen rewrites tearing a live display — until the
  test is green and verify.sh stays green; a person's terminal picture then equals the headless
  picture. (check: cargo test -p gb-cli --test t1_term)
- [x] (T1) checks/t1_repro.py, the reproduction as a runnable check (green by now — the
  symptom itself is pinned by t1_term.rs's red-first trace above): drive a raw pty at 160×80
  the way the reporter did — one key at a time with pauses (wait the status line, Enter to
  the floor) — parse the stream in true VT order (SGR before glyph, CUP-tracked), rebuild
  the 160×144 shade image, compare against the headless `--screenshot` reference with
  `checks/png.py cmp` (exact values, never our own capture); in the same increment extend
  gb-cli/tests/t1_term.rs with a case that runs the script (a changed test file, red while
  the script is absent — the TDD gate wants a test file added or changed with any source
  change) and add the CHECKS.md bullet. (check: python3 checks/t1_repro.py)
- [x] (T1) fix: the picture a person sees in a terminal equals the headless picture — no
  black bars / smeared text on the copyright screen, no garbled HUD/status artefacts during
  play; root cause per T1a's red trace (open candidates: per-cell colour state/order in the
  emitted SGR stream that colour-stripping captures cannot see, or the ~24 KB/frame
  full-screen rewrites tearing a live display at 59.7 fps). (check: python3 checks/t1_repro.py)
- [x] (T1) [ux] re-check (T1): a tester follows the report's own steps the way the reporter
  did — launch Libbet in a real terminal, watch the copyright screen, Enter into play, watch
  the bottom status/HUD — and confirms the fault is gone; the check drives that flow (one key
  at a time, with pauses) and judges the copyright capture against the headless reference of
  the same moment, and requires a readable status line during play. (check: printf
  'wait LIBBET\nsleep 3\nscreen /tmp/opencode/t1u.title.txt\nkey Enter\nsleep 3\nscreen
  /tmp/opencode/t1u.play.txt\nkey Escape\nended\n' | openloop play --size 160x80 --
  ./target/release/gb-cli roms/libbet.gb && ./target/release/gb-cli --headless --frames 200
  --screenshot /tmp/opencode/t1u.ref.png roms/libbet.gb && head -72 /tmp/opencode/t1u.title.txt
  > /tmp/opencode/t1u.game.txt && openloop look /tmp/opencode/t1u.game.txt --ref
  /tmp/opencode/t1u.ref.png -o /tmp/opencode/t1u.look.png > /tmp/opencode/t1u.look.txt 2>&1
  && python3 checks/lookgate.py /tmp/opencode/t1u.look.txt && sed -n '73p'
  /tmp/opencode/t1u.play.txt | grep -q LIBBET)

## Items

- [x] (T2) scale-to-fit terminal picture (goal change — ACCEPTANCE M4 rewritten; the ticket
  outranks GOAL's small-terminal message): the picture scales to the terminal window keeping
  the Game Boy's shape (full-size 1:1 at ≥160×73), no "terminal too small" refusal at usable
  sizes; `checks/m4.sh`'s too-small clause is replaced by a small-terminal gate (80×40 draws
  a real 80×72 GB-pixel picture — frame line + ≥1 shape, structural per the gif ruling), its
  full-size strict lookgate vs reference-dmg.png stays unweakened; the CHECKS.md term-mode
  bullet is rewritten to pin the scaling behaviour. (check: printf 'wait LIBBET\nsleep 2\nscreen
  /tmp/opencode/t2.txt\nkey Escape\nended\n' | openloop play --size 80x40 --
  ./target/release/gb-cli roms/libbet.gb && ! head -1 /tmp/opencode/t2.txt | grep -q 'too
  small' && head -36 /tmp/opencode/t2.txt > /tmp/opencode/t2.game.txt && openloop look
  /tmp/opencode/t2.game.txt -o /tmp/opencode/t2.png > /tmp/opencode/t2.look.txt 2>&1 && grep
  -q 'frame 80x72' /tmp/opencode/t2.look.txt && grep -qE '^[[:space:]]+[0-9]+x[0-9]+ #' /tmp/opencode/t2.look.txt)

## Items

- [x] [devops] Release prep: CHANGELOG.md has this goal's section for the manifest version — the
  release notes the release workflow would publish (the tag itself is a person's action, never a
  check); README/ARCHITECTURE upkeep is already proved by M9's check, and TRY-IT.md is dropped
  (it never existed and GOAL.md never names it) (check: v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p'
  Cargo.toml | head -1) && test -n "$v" && grep -qE "^#+ .*$v" CHANGELOG.md && echo changelog-ok)

## Items

- [x] (T1) repro ratchet — lead ruling: the reopen's "fix" half has no target. The reopened
  fault (copyright screen black where headless is white; a resize "fixing" it) does not
  reproduce at any reporter size on this tree — `checks/t1_repro_sizes.py` is green at 160×80,
  180×80, 250×110 and 100×40 (first drawn frame + settled picture, exact vs headless
  `--screenshot`, red-proven via `T1_REPRO_SIZES_BAD=1`) — and the program has no resize
  handling at all, so "only a resize makes it right" cannot occur in this build. What the goal
  really needs: the ratchet stays green under every terminal-path change (the regression guard
  for the reporter's fault class); the kitty/iTerm-specific symptom is T3's real-pixel work (T3
  ruling), and T1 closes via its [ux] re-check after that lands. (check: python3
  checks/t1_repro_sizes.py)
- [x] (T3) kitty graphics: detect a kitty-family terminal with the protocol's documented probe
  (query action `a=q` followed by DA1) and draw the 160×144 framebuffer as real pixels through
  the kitty graphics protocol (APC G chunks, whole-number scale from the window's pixel size) —
  the goal change replacing GOAL.md's half-block-only picture on capable terminals (ACCEPTANCE
  M4 rewritten; iTerm2 answers the APC G protocol too, per its own doc). Red-first: a pty
  harness answering the probe must see image chunks whose decoded pixels equal a headless
  `--screenshot` of the same frame count at the whole-number scale. (check: cargo test -p
  gb-cli --test kitty_graphics)
- [x] (T3) sixel + iTerm + fallback: when the APC G probe is not answered, use sixel if the
  terminal answers its documented query, and iTerm inline images (OSC 1337 `File=`) on iTerm2's
  Feature Reporting, else keep the current half-block path untouched. Red-first: a harness
  answering the sixel query gets sixel data for the framebuffer; an iTerm-only harness gets
  OSC 1337 image data; a plain pty still gets half-blocks (`checks/t1_repro.py` stays green).
  (check: cargo test -p gb-cli --test gfx_alt)
- [x] (T2) integer-scale fallback: every window size shows a clean half-block picture — integer
  scale and centring when it fits, no blotches at 250×110, no scattered dots at 180×80, no
  white strip at 100×40, status line readable (the reopened T2 sizes). Red-first: at each size
  the rebuilt terminal picture equals a headless `--screenshot` downscaled by the integer-scale
  rule, exact RGB, no unpainted cells inside the picture; keeps `checks/t1_repro_sizes.py`
  green under the new rule in the same increment. (check: cargo test -p gb-cli --test t2_sizes)
- [x] (T1) [ux] re-check (T1): a tester follows the report's own steps the way the reporter
  would — launch Libbet, watch the copyright screen from the first drawn frame without touching
  the window, one key at a time with pauses — and the terminal picture equals the headless
  picture exactly at the reporter's sizes from the first frame, then quits clean. (check:
  python3 checks/t1_ux.py)
- [x] fix: land the T1 re-check's own named check — apply checks/t1_ux.py from
  .git/openloop-attempt-20261218-171129.796649239.patch and git commit it (the NOTES-only
  commit filter has dropped it three times) (check: python3 checks/t1_ux.py)
- [x] [ux] re-check: checks/t1_ux.py absent (rc2 "No such file or directory", git log --all
  empty) — steps that showed it: ls checks/t1_ux.py; python3 checks/t1_ux.py;
  git log --all -- checks/t1_ux.py

## Items

- [x] M10 [ux] Release play: a fresh tester, blind to the author's notes, installs the product the
  way the README says and uses it like a first-time person (plays it), and judges whether it is
  what such a person expects — the check drives that install-and-play itself: a fresh clone builds
  the release binary, it boots Libbet to the status line, Enter reaches the Closet floor, Up rolls
  the marble (the capture differs), the capture is the real floor, Esc quits clean (check: rm -rf
  /tmp/opencode/m10 && git clone -q . /tmp/opencode/m10 && cargo build --release --manifest-path
  /tmp/opencode/m10/Cargo.toml && printf 'wait LIBBET\nsleep 9\nkey Enter\nsleep 3\nscreen
  /tmp/opencode/m10.rest.txt\nkey Up\nsleep 1\nscreen /tmp/opencode/m10.roll.txt\nkey Escape\nended\n'
  | openloop play --size 160x80 --pace 0 -- /tmp/opencode/m10/target/release/gb-cli
  /tmp/opencode/m10/roms/libbet.gb && ! cmp -s /tmp/opencode/m10.rest.txt
  /tmp/opencode/m10.roll.txt && head -72 /tmp/opencode/m10.roll.txt >
  /tmp/opencode/m10.game.txt && openloop look /tmp/opencode/m10.game.txt -o
  /tmp/opencode/m10.look.png > /tmp/opencode/m10.look.txt 2>&1 && python3 checks/lookshape.py
  /tmp/opencode/m10.look.txt 64)

## Items

- [x] (T4-a) fix (urgent): kitty strobe — the whole Libbet picture blinks while the game runs, not usable to play. New test t4_strobe in gb-cli/tests/t4_kitty.rs, red first on the current tree (trace recorded in NOTES): drive the real binary on a raw pty that answers the kitty probe the way kitty does (APC `a=q` + DA1, CSI 14t pixel size — the documented probe, wiki/Terminal Graphics), one key at a time with pauses (wait the status line, Enter into the floor), and judge the raw stream's geometry, not just pixels: exactly one full-screen clear for the whole run (entry only — no per-frame clear) and each frame a single kitty put with the previous image deleted exactly once (no accumulation). Fix the kitty frame path in graphics.rs / term.rs until the test is green (the picture no longer blinks in play) and `./verify.sh` stays green. (check: `cargo test -p gb-cli --test t4_kitty -- t4_strobe`)
- [x] (T4-b) fix (urgent): kitty resize staleness — after a window resize an older copy of the screen (the story text) stays visible to the right of the picture. Extend gb-cli/tests/t4_kitty.rs with t4_resize, red first on the current tree (trace in NOTES): SIGWINCH-resize the pty wider mid-play and judge the raw stream's geometry — the rebuilt picture fills exactly the new picture area with no stale pixels outside it (the old copy gone). Fix the kitty resize handling in graphics.rs / term.rs until the test is green and `./verify.sh` stays green. (check: `cargo test -p gb-cli --test t4_kitty -- t4_resize`)
- [x] (T4-c) fix (urgent): kitty help line drawn in two pieces (half under the picture, half cut off at the right edge) — it must appear in full on one row inside the terminal. Extend gb-cli/tests/t4_kitty.rs with t4_status, red first on the current tree (trace in NOTES): the help/status line appears in full on one row inside the terminal, and the final image compares exact against a headless `--screenshot` of the same frame count at the window's whole-number scale (reference, never our own capture). Fix the kitty status path in graphics.rs / term.rs until the test is green, `./verify.sh` stays green, and the CHECKS.md bullet (t4-kitty) lands in the same increment. (check: `cargo test -p gb-cli --test t4_kitty`)
- [x] (T4) [ux] re-check (T4): a tester follows the report's own steps the way the reporter did — launch Libbet in a kitty terminal (raw pty answering the probe; `openloop play` runs under tmux and is blind to the rung), watch the title and copyright settle, Enter into the floor one key at a time with pauses, resize the window wider mid-play, watch the status/help line — and confirms the fault is gone: no strobe (≤1 clear), no stale picture after the resize, help line intact, final picture equal to headless, `q` quits clean. The script lands in this increment (red on the pre-fix tree, green after), evidence `.git/openloop-evidence/t4_ux.txt`. (check: `python3 checks/t4_ux.py`)
- [x] [ux] re-check: T4 — confirm the landed fixes with the in-tree script on a fresh start: title/copyright settle + Enter into the floor one key at a time with pauses (strobe), mid-play resize (staleness), status/help row watch, final picture vs headless, `q` clean quit — `python3 checks/t4_ux.py` green on HEAD; no new faults found. (check: `python3 checks/t4_ux.py`)
- [x] fix: checks/t4_ux.py is missing from a clean HEAD — the closed T4 re-check item and this re-check's own check name it, but `python3 checks/t4_ux.py` exits 2 "No such file or directory" (23rd instance: landing commits orphaned by notes-only resets). Land it with plain git from the orphan (`git show 0a6e652:checks/t4_ux.py > checks/t4_ux.py`, sha256 9c5cbdeaccc84c5f6adb30257c1e35ef3b1c9091a78b76f162ca926c0d13c047 — the recovered copy is green from /tmp: "t4-ux: ok — settle+parity, no strobe (1 clear), resize rebuild, help row, q clean") and commit it together with NOTES.md so it survives a notes-only reset. (check: `python3 checks/t4_ux.py`)
- [x] [ux] re-check: T4 fix — the missing in-tree check: on a fresh tree `python3 checks/t4_ux.py` exits 0 ("t4-ux: ok"); the step that showed the fault is the named check itself, rc2 "No such file or directory" on clean HEAD.

## Items

- [x] (T5) ratchet (urgent; premise-false ruling — the fault does not reproduce on this tree): at 173×56 with no graphics replies the half-block picture is already correct (session trace: s=2, 80×36 centred, 2880/2880 painted, 160:72 shape, first frame AND settled picture identical to the headless s-downscale, flipped refs go red — wiki Terminal Graphics, NOTES [t5] 1219), so there is no red-first test to write and no layout()/scale() change to make; what is missing is a permanent lock at the reporter's size, which no existing check covers (t2_sizes: 250×110/180×80/100×40; t1_repro_sizes: +160×80; m4: 80×40). Land checks/t5_sizes.py in-tree reusing the proven checks/t1_repro_sizes.py parser (never a new scratch parser): raw pty at 173×56 with nothing answering the probes (the reported half-block path), wait the status line, let the title settle, rebuild the raw VT stream in true VT order, compare the first drawn frame and the settled picture exactly against a fresh headless `--screenshot` of the same frame count downscaled by the integer-scale rule (uniform s×s blocks, darkest per channel, exact RGB, independent reader, never our own capture); assert the 160:72 shape (not wider than tall), no unpainted cells inside the picture, no clipping, a readable status row; a negative control (flipped refs) must go red; keep `--test t2_sizes` and `checks/t1_repro_sizes.py` green; add the CHECKS.md bullet **t5-sizes** (M4/T5) in the same increment; commit the script together with NOTES.md so a notes-only reset cannot orphan it (23 instances). No product change. (check: `python3 checks/t5_sizes.py`)
- [x] (T5) [ux] re-check (T5): a tester follows the report's own steps the way the reporter did — launch Libbet in a 173×56 terminal without graphics (raw pty, no replies), watch the title screen from the first drawn frame — and confirms the picture is legible: the rebuilt picture equals the headless reference downscaled by the layout rule exactly (uniform blocks, 160:72 shape, readable status row), then quits clean (`q`, rc 0, terminal restored). There is no fix to confirm (premise-false ruling above) — the re-check proves the reporter's scenario is met on a fresh build. The script lands in this increment as checks/t5_ux.py, committed together with NOTES.md so a notes-only reset cannot orphan it, evidence `.git/openloop-evidence/t5_ux.txt`. (check: `python3 checks/t5_ux.py`)

## Items

- [x] (T6) reproduce+fix test-first (urgent): real-kitty picture never appears — in a real kitty window (`openloop play --terminal kitty`; the program sees the real TERM, probe answers and graphics) Libbet draws only its status line and the picture stays black (lead trace 2026-12-19 06:54: the ticket's own command exits rc0 — the watch guard passes on a picture that never appears — yet both saved screenshots are 1683330/1685616 px shade 0). NOTES records no diagnosis yet, so diagnose here: compare the real kitty DA1/APC probe exchange and frame cadence against the documented protocol and the wiki Terminal Graphics article (checks/t4_kitty_pty.py answers the probes the way *we* expect kitty to — that gap is the suspect). Write the failing reproduction FIRST in its own test file gb-cli/tests/t6_kitty.rs — drive the real binary on a pty answering DA1/APC the way documented real kitty does, assert detection settles once and the picture area is non-blank and equals a headless `--screenshot` reference — see it red on the current tree, then fix graphics.rs / term.rs so the picture is visible and stable in real kitty; keep t4_strobe/t4_resize/gfx_alt/kitty_graphics/tmux_fallback and `./verify.sh` green; commit together with NOTES.md. (check: `cargo test -p gb-cli --test t6_kitty && ./verify.sh`)
- [x] (T6) reproduce harness lands green (urgent): land checks/t6_kitty.py in the proven checks/t5_sizes.py / checks/t1_ux.py pattern — drive the ticket's exact scenario (`openloop play --terminal kitty --size 165x75`, wait the status line, `watch 5s` on the title and after Enter, keys one at a time with pauses, q), judge the saved screenshots against a fresh headless `--screenshot` of the same frame count downscaled by the window's whole-number scale (independent PIL reader, reference never our own capture), fail on blank/half-drawn samples and on a picture that never appears — green on the now-fixed tree; keep the CHECKS.md **t6-kitty** (T6) bullet (already filed) accurate to the landed script; commit together with NOTES.md in one commit (the loop's notes-only reset orphans non-notes writes — 33 instances; recover with `git show <orphan>:path` if dropped). (check: `python3 checks/t6_kitty.py`)
- [x] (T6) fix (urgent): real-kitty picture — gb-cli must settle on the real kitty protocol: diagnose from the trace (checks/t4_kitty_pty.py answers the probes the way *we* expect kitty to; real kitty's DA1/APC answers and image rendering evidently differ — compare the real probe exchange and frame cadence against the documented protocol and the wiki Terminal Graphics article), then fix graphics.rs / term.rs so the picture is visible and stable in real kitty (detection settles once, no blank/half-drawn samples); keep t4_strobe/t4_resize/gfx_alt/kitty_graphics/tmux_fallback and `./verify.sh` green. (check: `python3 checks/t6_kitty.py`)
- [x] (T6) [ux] re-check (T6): a tester follows the report's own steps the way its reporter did — the ticket's exact command under `openloop play --terminal kitty --size 165x75` (sleep 3, screen, watch 5s, key Return, watch 5s, key q, ended) — and confirms the fault is gone: the picture is visible from the first drawn frame, no flicker or blank while the game runs, the screenshot shows the full game picture, q quits clean. (check: `printf '%s\n' 'sleep 3' 'screen /tmp/opencode/t6re.txt' 'watch 5s /tmp/opencode/t6re.png' 'key Return' 'watch 5s /tmp/opencode/t6re2.png' 'key q' 'ended' | openloop play --terminal kitty --size 165x75 -- ./target/release/gb-cli roms/libbet.gb && python3 checks/t6_kitty.py`)
- [x] fix: [ux] clean exit prints no error — after `q`/`Esc` quits the game normally, the pane returns to the shell prompt with no "terminal size unknown" (or any error) message; a clean quit is silent (check: `printf 'wait LIBBET\nkey q\nended\nabsent terminal size unknown\n' | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb`)
- [x] fix: [ux] clean exit is silent — the clean q/Esc path falls through term::run()'s Ok into too_small(None) and prints "gb-cli: terminal size unknown — run gb-cli in a terminal"; return before that so a clean quit prints nothing (check: `printf 'wait LIBBET\nkey q\nended\nabsent terminal size unknown\n' | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb`)
- [x] fix: [ux] arrows do nothing on the play floor — at 173x56 the game reaches the four-shade tutorial floor after two Enters, but Up/Right cause no screen change within 1 s (two fresh starts; screens 14/15/16 and 18-repro-floor/right/up byte-identical) — a person cannot roll Libbet, so M8's "a person rolls with arrows" is not met; make a direction press on the floor visibly roll the character (check: `{ printf 'wait LIBBET\nsleep 4\nkey Enter\nsleep 2\nkey Enter\nsleep 2\nscreen /tmp/opencode/uxfloor0.txt\nkey Up\nsleep 1\nscreen /tmp/opencode/uxfloor1.txt\nkey q\nended\n' | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb; } && ! cmp -s /tmp/opencode/uxfloor0.txt /tmp/opencode/uxfloor1.txt`)
- [x] fix: [ux] arrows do not roll Libbet on the play floor — Up/Right/Down produce no screen change within 1 s on the tutorial floor at 173x56 (fresh start: 02-after-up/03-after-right/04-after-down byte-identical to 01-floor, openloop look "changes since before: none, the frames are identical"), only Left moves the character (05-after-left, 44 px at the black 24x24 shape) — a person cannot roll, M8's "a person rolls with arrows" not met; make every direction press visibly roll the character (check: `d=$(mktemp -d); { printf 'wait LIBBET\nsleep 4\nkey Enter\nsleep 2\nkey Enter\nsleep 2\nscreen %s/0.txt\nkey Up\nsleep 1\nscreen %s/1.txt\nkey Right\nsleep 1\nscreen %s/2.txt\nkey Down\nsleep 1\nscreen %s/3.txt\nkey Left\nsleep 1\nscreen %s/4.txt\nkey q\nended\n' "$d" "$d" "$d" "$d" "$d" | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb >/dev/null; } && m=0 && for i in 0 1 2 3; do ! cmp -s "$d/$i.txt" "$d/$((i+1)).txt" && m=$((m+1)); done; [ "$m" -eq 4 ]`)
- [x] fix: [ux] all four arrows visibly roll the character on the tutorial floor — single taps of Up/Right/Down leave the floor byte-identical (02/03/04 vs 01) and 3-5 taps per direction move only a 13-21 px blink strip with the character square unmoved in openloop look (06-floor-start..10-after-5-down); Left's press shows the same strip, not a roll (look 06 vs 07: 13 px) — make every direction press roll the character (check: `d=$(mktemp -d); { printf 'wait LIBBET\nsleep 4\nkey Enter\nsleep 2\nkey Enter\nsleep 2\nscreen %s/0.txt\nkey Up\nsleep 1\nscreen %s/1.txt\nkey Right\nsleep 1\nscreen %s/2.txt\nkey Down\nsleep 1\nscreen %s/3.txt\nkey Left\nsleep 1\nscreen %s/4.txt\nkey q\nended\n' "$d" "$d" "$d" "$d" "$d" | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb >/dev/null; } && m=0 && for i in 0 1 2 3; do ! cmp -s "$d/$i.txt" "$d/$((i+1)).txt" && m=$((m+1)); done; [ "$m" -eq 4 ]`)
- [x] fix: [ux] every direction press visibly rolls the character on the tutorial floor — at 173x56 single taps of Up/Right/Down leave the floor byte-identical and Left moves only a blink strip with the black 24x24 character square unmoved (two fresh runs: m=1 and m=2 of 4 pairs differ; look 05-after-left --before 01-start: 44 px red at x=86..109 y=38..71, square same position) — make each arrow press roll the character (check: `d=$(mktemp -d); { printf 'wait LIBBET\nsleep 4\nkey Enter\nsleep 2\nkey Enter\nsleep 2\nscreen %s/0.txt\nkey Up\nsleep 1\nscreen %s/1.txt\nkey Right\nsleep 1\nscreen %s/2.txt\nkey Down\nsleep 1\nscreen %s/3.txt\nkey Left\nsleep 1\nscreen %s/4.txt\nkey q\nended\n' "$d" "$d" "$d" "$d" "$d" | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb >/dev/null; } && m=0 && for i in 0 1 2 3; do ! cmp -s "$d/$i.txt" "$d/$((i+1)).txt" && m=$((m+1)); done; [ "$m" -eq 4 ]`)
# PLAN.md — gb-cli

## Shape of the ladder (how the required order maps onto ACCEPTANCE.md)

- **Walking skeleton = M1–M4**: the thinnest path through every module of ARCHITECTURE.md —
  `cartridge → cpu → mmu → ppu → gb` (gb-core) then `main`/`term` (gb-cli) — from a ROM on disk
  to what the user sees: M1 builds, M2 shows the cartridge header, M3a/M3b/M3 draw the picture
  headless, M4 shows it in the terminal. From M4 on the product runs end to end.
- **Deepening correctness = M5–M7**: the CPU test ROMs, instruction timing, Gameboy Doctor-exact
  logs.
- **MVP = M8** (ACCEPTANCE marks it "(MVP)"): a real program — Libbet — runs and is played in the
  intended frontend (the terminal). ACCEPTANCE's ladder places the MVP after the correctness
  rungs, and items follow ACCEPTANCE's milestone order.
- **Polish and exact conformance = M9 + Release prep**, then **M10** the release play.
- Labels: every item carries the ACCEPTANCE.md milestone it delivers (the item that completes
  ACCEPTANCE M4 is `M4`); steps on the way to a milestone carry that milestone plus a letter
  (`M3a`, `M3b`, then `M3`). Items are never numbered in plan order. Checks/devops/ux items serve
  no single milestone and carry no M label.
- Checks: the [checks] increment builds `checks/m1.sh … checks/m9.sh`, one small script per
  ACCEPTANCE milestone; each exits 0 exactly when its milestone is met, and none tests PLAN.md or
  the loop's own files. Milestone items are proven by running their script; rung checks are inline
  shell commands. No check requires a person's action.
- **Ruling (tags / releases / merges)**: GOAL.md's "Done means" and ACCEPTANCE M9 speak of pushing
  a `v*` tag and a published GitHub Release; a person merges and pushes tags, so no check may
  require one. The release is proved locally instead: the release workflow exists, parses and
  declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints
  it. CHECKS.md does not exist yet, so no old check is retired; any future check asking for a tag,
  release or merge is rewritten to this local proof.
- Test data: `roms/dmg-acid2.gb` (MIT) + `roms/libbet.gb` (zlib) + `roms/LICENSES.md` are
  committed; Blargg ROMs and `reference-dmg.png` are downloaded at test time into a git-ignored
  `test-roms/` (the [checks] increment adds it to .gitignore) from their REFERENCES.md URLs with
  the recorded sha1s; `gameboy-doctor` (MIT) is cloned and built into `test-roms/` for M7. Build
  output and binaries never get committed.
- UX groups: skeleton M1–M4 gets [ux] #1 (M4 is the first milestone that gives a person something
  to use as intended — a real program playing in the intended frontend); deepening+MVP M5–M8 gets
  [ux] #2 (Libbet plays); the M9/release-prep phase ends in the M10 release play itself.
- **Ticket ladder (2026-12-18 reopenings + T3, all urgent)**: the reporter reopened T1/T2 and
  filed T3. T1's red repro came back premise-false (lead ruling: the fault does not reproduce at
  any reporter size on this tree and the program has no resize handling, so the item is now the
  four-size ratchet, green) — the chain therefore leads with T3's real-pixel rungs (kitty, then
  sixel/iTerm/fallback: the goal change that replaces GOAL.md's half-block-only picture on
  capable terminals; ACCEPTANCE M4 rewritten), then T2's integer-scale fallback cleanup, then
  T1's [ux] re-check closes the reporter's scenario. The registry's recorded greens only drive
  160×80/80×40 ptys and did not cover the reopened symptoms, so the archived `[x]` T1/T2 items
  were re-verified by red-first repro inside these chains, not trusted.

- **Ticket T6 (2026-12-19, urgent) — CLOSED**: the real-kitty picture never appeared (lead trace 06:54:
  the ticket's own command rc0, watch passes, yet both screenshots 1683330/1685616 px shade 0 — the watch
  guard alone is not the gate); fixed by alternating kitty image ids (each frame's delete removes the image
  buried under the displayed one), locked by checks/t6_kitty.py + the t6-kitty-picture bullet (MILESTONE-MET
  rc=0 on 92f99c8; no source drift since — the recorded pass stands). The unchecked ladder now leads with the
  floor-arrow roll fix (dead d-pad on the tutorial floor — QA's six fresh runs 09:06→10:02, no source landed;
  LESSONS:58 floor-seed diagnosis vs QA evidence to be reconciled by the fix session), then its re-check, the
  clean-exit re-check, and the M4 resize refit (independent emulated-pty test, stays below).

## Items

- [ ] fix: [ux] arrow presses do not roll Libbet on the tutorial floor — at 173x56 single taps of Up/Right/Down leave the floor byte-identical and Left moves only a blink strip with the black 24x24 character square unmoved (fresh runs: m=1 of 4 pairs differ; look 05-after-left --before 01-start: 43 px red at x=86..109 y=38..71, square same position; second run Up×3 changes only blink pixels inside the square, Down×2 and X identical) — make every direction press roll the character (check: `d=$(mktemp -d); { printf 'wait LIBBET\nsleep 4\nkey Enter\nsleep 2\nkey Enter\nsleep 2\nscreen %s/0.txt\nkey Up\nsleep 1\nscreen %s/1.txt\nkey Right\nsleep 1\nscreen %s/2.txt\nkey Down\nsleep 1\nscreen %s/3.txt\nkey Left\nsleep 1\nscreen %s/4.txt\nkey q\nended\n' "$d" "$d" "$d" "$d" "$d" | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb >/dev/null; } && m=0 && for i in 0 1 2 3; do ! cmp -s "$d/$i.txt" "$d/$((i+1)).txt" && m=$((m+1)); done; [ "$m" -eq 4 ]`)
- [ ] [ux] re-check: floor arrows roll — merged duplicates (five re-checks of the same fault): fresh 173x56 start, two Enters to the tutorial floor, single taps Up/Right/Down/Left each change the screen within 1 s and openloop look shows the black 24x24 character square moving per press (the reported fault: Up/Right/Down byte-identical to 01-floor, Left only a 13-21 px blink strip with the square unmoved — 01-start..05-after-left, 06-floor-start..10-after-5-down, 12-after-X-up, two fresh starts) — judged after the fix check above passes rc0 with m=4
- [ ] [ux] re-check: clean-exit silence — merged duplicates: the message on M4-1219-0856 screens 03-after-esc/05-acid-after-q, the Escape and second-ROM reproductions, and the T5 fresh-start leg — the fix's check passes rc0 and all three legs are silent (check: `printf 'wait LIBBET\nkey q\nended\nabsent terminal size unknown\n' | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb && printf 'wait LIBBET\nkey Escape\nended\nabsent terminal size unknown\n' | openloop play --size 173x56 -- ./target/release/gb-cli roms/libbet.gb && printf 'wait DMG-ACID2\nkey q\nended\nabsent terminal size unknown\n' | openloop play --size 173x56 -- ./target/release/gb-cli roms/dmg-acid2.gb`)
- [ ] M4 resize refit: after a window resize the picture keeps the startup area (480×432 on the kitty probe pty — "resize keeps the old (480,432) picture area", routed here by every t4_ux run since the T4 chain but never filed) instead of refitting to the largest whole scale the new window allows, so making the window bigger never improves the picture (ACCEPTANCE M4: "full-size 1:1 when ≥160×73"). Extend gb-cli/tests/t4_kitty.rs with a refit leg, red on the current tree (trace in NOTES): SIGWINCH the probe-answering pty wider mid-play and judge the raw stream — the rebuilt picture's area must equal the largest integer scale that fits the new window, exact against a headless `--screenshot` of the same frame count at that scale (reference, never our own capture), with no stale pixels outside it; keep t4_strobe/t4_resize green and `./verify.sh` green. (check: `cargo test -p gb-cli --test t4_kitty`)








- [x] regression [done-gate]: 1 check(s) fail at the DONE claim: `rm -rf /tmp/opencode/m10 && git clone -q . /tmp/opencode/m10 && cargo build --release --manifest-path /tmp/opencode/m10/Cargo.toml && printf 'wait LIBBET\nsleep 9\nkey Enter\nsleep 3\nscreen /tmp/opencode/m10.rest.txt\nkey Up\nsleep 1\nscreen /tmp/opencode/m10.roll.txt\nkey Escape\nended\n' | openloop play --size 160x80 --pace 0 -- /tmp/opencode/m10/target/release/gb-cli /tmp/opencode/m10/roms/libbet.gb && ! cmp -s /tmp/opencode/m10.rest.txt /tmp/opencode/m10.roll.txt && head -72 /tmp/opencode/m10.roll.txt > /tmp/opencode/m10.game.txt && openloop look /tmp/opencode/m10.game.txt -o /tmp/opencode/m10.look.png > /tmp/opencode/m10.look.txt 2>&1 && python3 checks/lookshape.py /tmp/opencode/m10.look.txt 64`. Run `/home/openloop/.local/bin/openloop gate 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'` to see them fail (never the bare gate: it runs every check and can outlast your session; the next DONE claim does that). Make them all pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md; when they cannot both hold and GOAL.md settles which is right, retire the outdated one by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'`)
- [x] regression [try-it]: write TRY-IT.md, the guide a person follows to check this goal themselves: what to install or build, then numbered steps, each with the exact command or keys to type and what they should see (quote the real output or name the screenshot from .git/openloop-evidence it should match), ending with how to quit. Take every step from what the play tests and checks actually ran (their evidence under .git/openloop-evidence and their real output in NOTES.md), never from memory, and cover each outcome in GOAL.md's "Success looks like". Run an example yourself if its evidence is missing or predates a relevant change. (check: `sh -c 'g=$(git log -1 --format=%H -- GOAL.md); t=$(git log -1 --format=%H -- TRY-IT.md); test -n "$t" && { test -z "$g" || git merge-base --is-ancestor "$g" "$t"; }'`)
- [x] regression [done-gate]: 1 check(s) fail at the DONE claim: `./checks/m8.sh`. Run `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a'` to see them fail (never the bare gate: it runs every check and can outlast your session; the next DONE claim does that). Make them all pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md; when they cannot both hold and GOAL.md settles which is right, retire the outdated one by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a'`)
- [x] regression [done-gate]: 2 check(s) fail at the DONE claim: `./checks/m8.sh`; `rm -rf /tmp/opencode/m10 && git clone -q . /tmp/opencode/m10 && cargo build --release --manifest-path /tmp/opencode/m10/Cargo.toml && printf 'wait LIBBET\nsleep 9\nkey Enter\nsleep 3\nscreen /tmp/opencode/m10.rest.txt\nkey Up\nsleep 1\nscreen /tmp/opencode/m10.roll.txt\nkey Escape\nended\n' | openloop play --size 160x80 --pace 0 -- /tmp/opencode/m10/target/release/gb-cli /tmp/opencode/m10/roms/libbet.gb && ! cmp -s /tmp/opencode/m10.rest.txt /tmp/opencode/m10.roll.txt && head -72 /tmp/opencode/m10.roll.txt > /tmp/opencode/m10.game.txt && openloop look /tmp/opencode/m10.game.txt -o /tmp/opencode/m10.look.png > /tmp/opencode/m10.look.txt 2>&1 && python3 checks/lookshape.py /tmp/opencode/m10.look.txt 64`. Run `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a' 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'` to see them fail (never the bare gate: it runs every check and can outlast your session; the next DONE claim does that). Make them all pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md; when they cannot both hold and GOAL.md settles which is right, retire the outdated one by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a' 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'`)
- [x] regression [done-gate]: 6 check(s) fail at the DONE claim: `./checks/m4.sh`; `printf 'wait LIBBET\nkey Escape\nended\n' | openloop play --size 160x80 -- cargo run -q -p gb-cli -- roms/libbet.gb && cargo test -q -p gb-core --test libbet_title`; `./checks/m8.sh`; `printf 'wait LIBBET\nsleep 3\nscreen /tmp/opencode/t1u.title.txt\nkey Enter\nsleep 3\nscreen /tmp/opencode/t1u.play.txt\nkey Escape\nended\n' | openloop play --size 160x80 -- ./target/release/gb-cli roms/libbet.gb && ./target/release/gb-cli --headless --frames 200 --screenshot /tmp/opencode/t1u.ref.png roms/libbet.gb && head -72 /tmp/opencode/t1u.title.txt > /tmp/opencode/t1u.game.txt && openloop look /tmp/opencode/t1u.game.txt --ref /tmp/opencode/t1u.ref.png -o /tmp/opencode/t1u.look.png > /tmp/opencode/t1u.look.txt 2>&1 && python3 checks/lookgate.py /tmp/opencode/t1u.look.txt && sed -n '73p' /tmp/opencode/t1u.play.txt | grep -q LIBBET`; `printf 'wait LIBBET\nsleep 2\nscreen /tmp/opencode/t2.txt\nkey Escape\nended\n' | openloop play --size 80x40 -- ./target/release/gb-cli roms/libbet.gb && ! head -1 /tmp/opencode/t2.txt | grep -q 'too small' && head -36 /tmp/opencode/t2.txt > /tmp/opencode/t2.game.txt && openloop look /tmp/opencode/t2.game.txt -o /tmp/opencode/t2.png > /tmp/opencode/t2.look.txt 2>&1 && grep -q 'frame 80x72' /tmp/opencode/t2.look.txt && grep -qE '^[[:space:]]+[0-9]+x[0-9]+ #' /tmp/opencode/t2.look.txt`; `rm -rf /tmp/opencode/m10 && git clone -q . /tmp/opencode/m10 && cargo build --release --manifest-path /tmp/opencode/m10/Cargo.toml && printf 'wait LIBBET\nsleep 9\nkey Enter\nsleep 3\nscreen /tmp/opencode/m10.rest.txt\nkey Up\nsleep 1\nscreen /tmp/opencode/m10.roll.txt\nkey Escape\nended\n' | openloop play --size 160x80 --pace 0 -- /tmp/opencode/m10/target/release/gb-cli /tmp/opencode/m10/roms/libbet.gb && ! cmp -s /tmp/opencode/m10.rest.txt /tmp/opencode/m10.roll.txt && head -72 /tmp/opencode/m10.roll.txt > /tmp/opencode/m10.game.txt && openloop look /tmp/opencode/m10.game.txt -o /tmp/opencode/m10.look.png > /tmp/opencode/m10.look.txt 2>&1 && python3 checks/lookshape.py /tmp/opencode/m10.look.txt 64`. Run `/home/openloop/.local/bin/openloop gate 'plan M4 Terminal shows the game: the 160×144 framebuffer drawn wi' 'plan M8a Libbet boots to its start screens in the terminal — the ' 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a' 'plan (T1) [ux] re-check (T1): a tester follows the report'\''s own s' 'plan (T2) scale-to-fit terminal picture (goal change — ACCEPTANCE' 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'` to see them fail (never the bare gate: it runs every check and can outlast your session; the next DONE claim does that). Make them all pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md; when they cannot both hold and GOAL.md settles which is right, retire the outdated one by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M4 Terminal shows the game: the 160×144 framebuffer drawn wi' 'plan M8a Libbet boots to its start screens in the terminal — the ' 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a' 'plan (T1) [ux] re-check (T1): a tester follows the report'\''s own s' 'plan (T2) scale-to-fit terminal picture (goal change — ACCEPTANCE' 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'`)