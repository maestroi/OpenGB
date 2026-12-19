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

## Open / theory
- theory: real iTerm2 stacks inline images (home keeps the anchor, images
  persist); no macOS box here to test — the check judges the data, not iTerm2.
- ruled out: the reporter's kitty/iTerm garble on raw ptys at any size
  (DIRECTION ruling; t1-repro-sizes green, first frame included).
