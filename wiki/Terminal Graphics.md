# Terminal Graphics

The T3 goal change: real-pixel terminal pictures (kitty / sixel / iTerm2) with
the half-block path as fallback. See ARCHITECTURE.md (`graphics.rs`) and
NOTES.md [t3] for history.

## Backend cascade (verified)
- `graphics::detect()` probes on one tty, in order: kitty APC G (`a=q` + DA1,
  graphics-protocol.rst), sixel (DA1 level 4), iTerm2 (`OSC 1337;Capabilities`).
- Sixel query = DA1: **verified** — xterm ctlseqs (invisible-island.net/xterm/
  ctlseqs/ctlseqs.html): "CSI Ps c Send Device Attributes (Primary DA), DEC
  graphics terminals … Ps = 4 → Sixel graphics".
- iTerm2 Feature Reporting: **verified** — https://iterm2.com/feature-reporting/:
  query `OSC 1337;Capabilities`, reply `Capabilities=<FeatureString>`; code
  table: SIXEL=`Sx`, FILE=`F`. The table lists FOCUS_REPORTING as `F` too — a
  spec collision, so `F` answers for either; theory: a terminal advertising F
  without FILE is practically nonexistent (both are iTerm2 codes).

## Sixel encoding facts
- Bit order: bit 0 (LSB) = TOP row of the 6-row band. **Verified** — libsixel
  `src/tosixel.c`: `map[pix * width + x] |= (1 << i)` with `i` counting rows
  top→bottom per band (`for (y = i = 0; …)`, reset `i = 0` after 6 rows).
- Color registers `#n;2;r;g;b` are RGB *intensity percentages* 0–100
  (rgb = pct*255/100). **Verified** — Wikipedia "Sixel" (.git/openloop-ref)
  sample `#0;2;0;0;0` = "0%" black; libsixel snake.six header uses the form.
  Consequence: the four GOAL shades quantize to 100/67/33/0 % (±1 of 255/170/85/0).
- `$` = CR (same band row, col 0), `-` = LF (next band), `!n` = RLE.
  **Verified** — Wikipedia "Sixel"; libsixel tosixel.c emits `$` for DECGCR.
- snake.six/snake.png (libsixel images/) are NOT a pixel reference for each
  other: the PNG is the original photo, the .six its 167-color lossy
  quantization. **Verified** — sampled decode: 15086 distinct colors in the
  PNG, register pcts absent from it; the spec itself says "substantially
  similar". Use them only for convention checks (bit order, line control).

## Fallback (verified)
- A plain pty (nothing answered) keeps term.rs's half-block path: gfx_alt's
  `plain_pty_keeps_the_half_block_path` asserts half-block glyphs and no APC
  `a=T` / DCS sixel / `File=` output; `checks/t1_repro_sizes.py` stays green.
- tmux keeps the half-block path too (done-gate regression, verified): tmux 3.4
  answers DA1 with `ESC[?1;2;4c` (sixel level 4 — captured from a real pane),
  so the sixel rung triggered, but the pane's contents are text-only —
  `capture-pane` (and `openloop play`, which runs the program in a tmux session,
  `TMUX` set) is blind to every graphics rung and the six play-based gates (m4,
  m8, M8a, T1, T2, M10) saw blank screens. `detect()` now returns None with
  `TMUX` set without probing; GOAL.md's authoritative picture is the half-block
  drawing. Verified: `cargo test -p gb-cli --test tmux_fallback` (red pre-fix:
  "the tmux pane took the sixel rung"; green after), and the gates judge the
  picture again. The rungs stay for direct terminals: gfx_alt (3 passed),
  kitty_graphics (1 passed) on raw ptys without TMUX.
- verified: the T1 re-check gate `checks/t1_ux.py` (landed commit e6b6d14 from
  the attempt patch after 3 dropped commits) is green: `python3
  checks/t1_ux.py` → "t1-ux: ok — launch, first frame, keys with pauses, clean
  exit, terminal==headless at all 4 reporter sizes" rc0.

## Half-block scale (T2 reopen, verified)
- `layout()` picks the largest picture that fits at a whole-number scale
  s ∈ {1,2,4,8} (each divides 160 and 72 evenly → uniform blocks, centred);
  windows under 20×10 keep the clamped fractional fit so no size is refused.
  **Verified** — `cargo test -p gb-cli --test t2_sizes`: "3 passed" (rebuilt
  picture == headless s-downscale, exact RGB, at 250×110/180×80/100×40);
  red on the fractional-scale binary: "diff 2241 / 1390 / 436 px";
  `python3 checks/t1_repro_sizes.py`: "ok — all 4 sizes".
- ruled out: fractional scale-to-fit as the fallback rule — the reopen's
  blotches (250×110 drew 242 cols), scattered dots (180×80 drew a 175×158
  upscale) and white strip (100×40 drew 86 cols) are its uneven blocks.
 - verified (our build): 173×56 — the T5 ticket's repro (raw pty, no replies →
   half-block path) — is correct on this tree: s=1 needs 72 rows > 55 avail, so
   layout() draws s=2, 80×36 cells, centred (off_x=46), 2880/2880 painted, no
   clipping, 160:72 shape, readable status; first frame AND settled picture
   identical to the headless s-downscale (proven t1_repro_sizes parser; flipped
   refs go red: "5760 px differ"). T5 premise false (green-first is not red),
   so the item is a green ratchet: checks/t5_sizes.py locks 173×56 forever —
   green "t5-sizes: ok — 173x56 matches its headless reference (shape, painted,
   status)" rc0, red under T5_SIZES_BAD=1 ("5760 px differ" rc1). NOTES [t5]
   1219, evidence .git/openloop-evidence/t5_sizes.txt.

## Kitty frame cadence (T4-a, verified)
- The strobe was the kitty frame path retransmitting its put every frame with
  no delete (image accumulation). Fix: `graphics::apc_delete()`
  (`\x1b_Ga=d,d=i,i=1\x1b\\`, id = the frame image's id) before every frame's
  put in `term.rs::play_kitty`. **Verified** — our build: `cargo test -p gb-cli
  --test t4_kitty -- t4_strobe` (raw pty answering the documented probe,
  checks/t4_kitty_pty.py) judges the raw stream: exactly one full-screen clear
  total (entry only) and every image preceded by exactly one delete; red
  pre-fix ("69 images, 0 deletes"), green after. The protocol's own rule
  (graphics-protocol.rst): `a=d,d=i` deletes the image with id i; a delete
  aborts an upload in flight.
- Trap: a delete APC carries no `;` — parsers that split ctrl/payload at the
  first `;` of the whole remainder span two APCs. Find the APC's ST first
  (base64 payloads never contain ESC), then split. Caught by kitty_graphics's
  ApCatcher stalling on the new delete; fixed there without weakening its
  judgments.

## Kitty picture in a real window (T6, verified)
- Real kitty 0.32.2's own answers, dumped from inside a real window: APC
  `a=q` → `ESC_Gi=31;OK ESC \`; DA1 → `ESC[?62;c` (NOT `?62;22c` — the
  t4_kitty_pty.py guess; detect() never parses the DA1 answer, so it is
  inert); CSI 14t → `ESC[4;1275;1320t`; CSI 16t → `ESC[6;17;8t`. Kitty
  ACCEPTS our chunked full-size frames (`ESC_Gi=1;OK`) — the frame data was
  never the fault; the probe exchange was never the fault either.
- The defect (verified, our build in a real window): every frame deleted the
  very image id it retransmitted, so the displayed picture was removed before
  its replacement finished uploading — 5.9 MB at s=8 measures 0.061 s to
  write (~97 MB/s), longer than the 16.7 ms frame — the window is black in
  almost every sample (lead trace 99.87% shade 0). T4's delete-before-put
  removed accumulation but introduced this blank window on real kitty.
  Bisected in a real window: delete-of-displayed id → 2.0% baseline with one
  85.8% catch; alternating ids → 85.7% at all 4 sample times.
- The fix (verified): alternate image ids [1,2] — each frame's delete removes
  the image buried under the displayed one (spec: delete removes the image by
  id; placements stack, later on top), so the displayed picture is never
  blanked while its replacement uploads. Real window: the ticket's command →
  "play: 7 steps passed" rc0, both watches "no flicker"; `cargo test -p
  gb-cli --test t6_kitty` green (131 images, exact headless parity at f131
  s=8), red pre-fix. Evidence `.git/openloop-evidence/t6_kitty.txt`.
- ruled out: same-id retransmit without delete — kitty 0.32.2 does not
  replace an id's placement (picture never renders, 2.0% at all sample
  times); the DA1-answer guess as the fault (inert — see above).
- observation (our build): the kitty path is upload-bound — ~7-16 game-fps
  against wall clock in a kitty window (5.9 MB/frame); pre-existing since T3
  (same retransmit), not a T6 regression; the half-block path runs at full
  speed. The ticket's `sleep 3` catches the boot screen (headless: blank
  until ~f120).
- The reproduce harness landed (verified, our build in real kitty,
  checks/t6_kitty.py): the ticket's scenario drives `openloop play --terminal
  kitty --size 165x75` (wait LIBBET, sleep 3, screen title, watch 5s, Enter,
  watch 5s, sleep 6, screen play, Right/X/Right paused, q, ended); `screen
  FILE` in kitty saves FILE.png (a real screenshot) — a CLEAN `watch` saves no
  FILE (only a failing one saves its worst sample), so the judgable
  screenshots are the screen captures. Window 1321×1276 px, s=8, picture
  anchored at (0,0) (region exact vs headless). Judging: each capture's
  region must equal a fresh headless reference of a headless-verified static
  phase exactly — white boot (uniform white until the ~f70–f105 fade-in; the
  ticket's sleep 3 catches this phase, exact vs f40), title A (static
  f110–f360; the play screen at ~20 s lands here at 7–16 fps), phase B (static
  f540+). A black region ("picture never appears"), half-drawn or mid-fade
  samples match nothing → fail; T6_KITTY_BAD=1 flips the refs → red. Green
  rc0 on the fixed tree; unit lock checks/test_t6_kitty.py.

- **verified** (our build, 2026-12-23): the `checks/t6_kitty.py` harness was
  timing-broken by catch-up pacing (game time now keeps real time in a kitty
  window): `key Return` at ~8s lands on the responsive title, so watch2 caught
  the fade-in (3-6 of 54-58 samples blank) and the play screenshot reaches the
  seeded floor, which no headless replay matches pixel-exact (headless Start
  presses 450-660 all DIFF ~3.4k px from the terminal play picture; floor is
  seeded `rand() ^ nmis` at Start). Harness only: `sleep 3` after Return, play
  screenshot judged structurally (four shades, >= 120 non-white rows, differs
  from the title) while the title screenshot stays exact vs a static headless
  reference. Green in a real kitty window; `T6_KITTY_BAD=1` red. Related:
  [[Acceptance Checks]].

## kitty_graphics frame count (done-gate regression, verified our build)
- **verified** (our build): `opengb/tests/kitty_graphics.rs` assumed one complete
  APC G image = one game frame, so it compared the newest image against headless
  `--frames <image count>`. Catch-up pacing (commit 0919a2d, GOAL.md M6: step per
  elapsed interval, draw latest only) breaks that whenever a slow draw steps more
  than once — the judged image is then a later game frame. Red reproduced under
  CPU load with the gate's exact signature (`frames=150`, diff 32448 px, first
  divergent row 8 col 160 terminal #000000 vs headless #FFFFFF); green when fast.
  Fix (test only, no product change, no weakening — still pixel-exact vs an
  independent headless `--screenshot`): scan `Gb` in-process for the step count
  that reproduces the judged image, bounded by wall-clock elapsed since spawn
  and ≥ image count, then prove that count headless — the same pattern
  `t6_kitty.rs` already used. Under load: `frames=449` (150 images), diff 0 px.

## Open / theory
- theory: real iTerm2 stacks inline images (home keeps the anchor, images
  persist); no macOS box here to test — the check judges the data, not iTerm2.
- ruled out: the reporter's kitty/iTerm garble on raw ptys at any size
  (DIRECTION ruling; t1-repro-sizes green, first frame included).
