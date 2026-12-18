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

## Open / theory
- theory: real iTerm2 stacks inline images (home keeps the anchor, images
  persist); no macOS box here to test — the check judges the data, not iTerm2.
- ruled out: the reporter's kitty/iTerm garble on raw ptys at any size
  (DIRECTION ruling; t1-repro-sizes green, first frame included).
