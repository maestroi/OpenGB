# Pause

- **verified** (GOAL.md "How a person uses it"): `p` pauses and resumes; while paused the status line says `PAUSED` and the picture stays on screen; the status line lists every key, including `p`.
- **our build** (M6a, `opengb/src/term.rs`): the play loop toggles `paused` on a Press of `p`/`P`; while paused it skips `Gb::step` (framebuffer held exactly), ignores game keys, clears held buttons on toggle, and every draw closure receives a `paused` flag — half-block via `screen_text_sized_paused`, kitty/sixel via `status_text(..., paused)`. Status text: `... Esc/q: quit  p: pause`, plus `  PAUSED` while paused.
- **our build**: `cargo test -q -p opengb --test pause` → 3 passed; `openloop play --size 160x80` on `roms/libbet.gb`: paused capture contains `PAUSED`, head-72 picture bytes `cmp -s` identical to pre-`p` capture, line 73 lists `p: pause`, second `p` clears `PAUSED`.
- **our build** (100x40 long-title fix, `opengb/src/term.rs` `status_text`): single-space separators keep a 15-char title + all keys + `PAUSED` inside 100 columns; if a narrower window still cannot hold both, `PAUSED` leads the line. The old double-spaced line was 103 cells for RENEGADERUSH and clipped to `PAU`. `cargo test -p opengb --test pause` → 4 passed (new `paused_status_sized_100x40_long_title`, red on old code); `openloop play --size 100x40` on `test-roms/RenegadeRush.gb` → 7 steps passed, capture line 37 ends `... p: pause PAUSED`.
- **theory**: the iTerm2 rung has no status line, so `p` freezes its picture but cannot show `PAUSED` there; the half-block/kitty/sixel paths are the ones the check exercises.

Related: [[Terminal Graphics]]
