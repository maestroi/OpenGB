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
- [ ] (T2) scale-to-fit terminal picture (goal change — ACCEPTANCE M4 rewritten; the ticket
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
  -q 'frame 80x72' /tmp/opencode/t2.look.txt && grep -qE '^[[:space:]]+[0-9]+x[0-9]+ #')

- [x] [devops] Release prep: CHANGELOG.md has this goal's section for the manifest version — the
  release notes the release workflow would publish (the tag itself is a person's action, never a
  check); README/ARCHITECTURE upkeep is already proved by M9's check, and TRY-IT.md is dropped
  (it never existed and GOAL.md never names it) (check: v=$(sed -n 's/^version = "\([^"]*\)".*/\1/p'
  Cargo.toml | head -1) && test -n "$v" && grep -qE "^#+ .*$v" CHANGELOG.md && echo changelog-ok)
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