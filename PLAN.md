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

- [ ] (T1) [ux] re-check (T1): a tester follows the report's own steps the way the reporter
  would — launch Libbet, watch the copyright screen from the first drawn frame without touching
  the window, one key at a time with pauses — and the terminal picture equals the headless
  picture exactly at the reporter's sizes from the first frame, then quits clean. (check:
  python3 checks/t1_ux.py)

- [ ] fix: land the T1 re-check's own named check — apply checks/t1_ux.py from
  .git/openloop-attempt-20261218-171129.796649239.patch and git commit it (the NOTES-only
  commit filter has dropped it three times) (check: python3 checks/t1_ux.py)
- [ ] [ux] re-check: checks/t1_ux.py absent (rc2 "No such file or directory", git log --all
  empty) — steps that showed it: ls checks/t1_ux.py; python3 checks/t1_ux.py;
  git log --all -- checks/t1_ux.py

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

- [x] regression [done-gate]: 1 check(s) fail at the DONE claim: `rm -rf /tmp/opencode/m10 && git clone -q . /tmp/opencode/m10 && cargo build --release --manifest-path /tmp/opencode/m10/Cargo.toml && printf 'wait LIBBET\nsleep 9\nkey Enter\nsleep 3\nscreen /tmp/opencode/m10.rest.txt\nkey Up\nsleep 1\nscreen /tmp/opencode/m10.roll.txt\nkey Escape\nended\n' | openloop play --size 160x80 --pace 0 -- /tmp/opencode/m10/target/release/gb-cli /tmp/opencode/m10/roms/libbet.gb && ! cmp -s /tmp/opencode/m10.rest.txt /tmp/opencode/m10.roll.txt && head -72 /tmp/opencode/m10.roll.txt > /tmp/opencode/m10.game.txt && openloop look /tmp/opencode/m10.game.txt -o /tmp/opencode/m10.look.png > /tmp/opencode/m10.look.txt 2>&1 && python3 checks/lookshape.py /tmp/opencode/m10.look.txt 64`. Run `/home/openloop/.local/bin/openloop gate 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'` to see them fail (never the bare gate: it runs every check and can outlast your session; the next DONE claim does that). Make them all pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md; when they cannot both hold and GOAL.md settles which is right, retire the outdated one by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'`)
- [x] regression [try-it]: write TRY-IT.md, the guide a person follows to check this goal themselves: what to install or build, then numbered steps, each with the exact command or keys to type and what they should see (quote the real output or name the screenshot from .git/openloop-evidence it should match), ending with how to quit. Take every step from what the play tests and checks actually ran (their evidence under .git/openloop-evidence and their real output in NOTES.md), never from memory, and cover each outcome in GOAL.md's "Success looks like". Run an example yourself if its evidence is missing or predates a relevant change. (check: `sh -c 'g=$(git log -1 --format=%H -- GOAL.md); t=$(git log -1 --format=%H -- TRY-IT.md); test -n "$t" && { test -z "$g" || git merge-base --is-ancestor "$g" "$t"; }'`)
- [x] regression [done-gate]: 1 check(s) fail at the DONE claim: `./checks/m8.sh`. Run `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a'` to see them fail (never the bare gate: it runs every check and can outlast your session; the next DONE claim does that). Make them all pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md; when they cannot both hold and GOAL.md settles which is right, retire the outdated one by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a'`)
- [x] regression [done-gate]: 2 check(s) fail at the DONE claim: `./checks/m8.sh`; `rm -rf /tmp/opencode/m10 && git clone -q . /tmp/opencode/m10 && cargo build --release --manifest-path /tmp/opencode/m10/Cargo.toml && printf 'wait LIBBET\nsleep 9\nkey Enter\nsleep 3\nscreen /tmp/opencode/m10.rest.txt\nkey Up\nsleep 1\nscreen /tmp/opencode/m10.roll.txt\nkey Escape\nended\n' | openloop play --size 160x80 --pace 0 -- /tmp/opencode/m10/target/release/gb-cli /tmp/opencode/m10/roms/libbet.gb && ! cmp -s /tmp/opencode/m10.rest.txt /tmp/opencode/m10.roll.txt && head -72 /tmp/opencode/m10.roll.txt > /tmp/opencode/m10.game.txt && openloop look /tmp/opencode/m10.game.txt -o /tmp/opencode/m10.look.png > /tmp/opencode/m10.look.txt 2>&1 && python3 checks/lookshape.py /tmp/opencode/m10.look.txt 64`. Run `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a' 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'` to see them fail (never the bare gate: it runs every check and can outlast your session; the next DONE claim does that). Make them all pass together without weakening any; if two contradict (fixing one breaks another), change the outdated one's files or layout so both hold, and say which in NOTES.md; when they cannot both hold and GOAL.md settles which is right, retire the outdated one by adding `- **<old>** retired (superseded by <new>): <why, quoting GOAL.md>` to CHECKS.md (it holds only while <new> passes). (check: `/home/openloop/.local/bin/openloop gate 'plan M8 Libbet plays in terminal (MVP) — rework the MVP gate as a' 'plan M10 [ux] Release play: a fresh tester, blind to the author'\''s'`)