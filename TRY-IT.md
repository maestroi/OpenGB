# TRY-IT.md — check this goal yourself

`gb-cli` is a Game Boy (DMG) emulator you play in your terminal. This guide walks
through everything in GOAL.md's "Success looks like", one step at a time. Every
expected output below was produced by a real run on this tree (the checks in
`checks/` and the play tests whose evidence sits in `.git/openloop-evidence/`).

**What you need:** a terminal of at least 160 columns by 73 rows, Rust
(rustc/cargo — this repo is built with 1.100.1), and network access for step 2
(downloads the freely-available test ROMs; they are never committed).

## Install and build

1. Build from source (the README's path):

   ```sh
   cargo build --release
   ```

   You should end with a line like
   `Finished \`release\` profile [optimized] target(s) in 6.32s` (a fresh
   clone's build time, recorded in NOTES.md) and the binary lands in
   `target/release/gb-cli`. Confirm it:

   ```sh
   ./target/release/gb-cli --version
   ```

   → `gb-cli 0.1.0` (the version in the root `Cargo.toml`).

2. Download Blargg's test ROMs and dmg-acid2's reference picture into the
   git-ignored `test-roms/` folder (sha1-verified):

   ```sh
   ./checks/fetch-test-roms.sh
   ```

   → `test-roms: fetched and sha1-verified into test-roms/`
   (recorded in `.git/openloop-evidence/all-11-individuals-passed.txt`).

## Outcome 5 — cartridge headers (`--info`)

3. Print the header of each of the three ROMs:

   ```sh
   ./target/release/gb-cli --info roms/dmg-acid2.gb
   ./target/release/gb-cli --info test-roms/cpu_instrs/cpu_instrs.gb
   ./target/release/gb-cli --info roms/libbet.gb
   ```

   → the first block, exactly (rc 0):

   ```text
   title: DMG-ACID2
   type: ROM ONLY
   rom: 32 KiB
   ram: 0 KiB
   checksum: ok
   ```

   The second prints `title: CPU_INSTRS` / `type: MBC1` / `rom: 64 KiB`,
   the third `title: LIBBET` / `type: ROM ONLY` / `rom: 32 KiB` — all three
   end `checksum: ok` (GOAL outcome 5; all three re-run on this tree).

## Outcome 1 — CPU (Blargg's `cpu_instrs`)

4. The all-in-one ROM reports every test over the emulated link cable:

   ```sh
   ./target/release/gb-cli --headless --serial test-roms/cpu_instrs/cpu_instrs.gb | tail -1
   ```

   → `Passed all tests` — the ROM's own final string. Above it, one line
   carries the 11 markers, exactly:

   ```text
   01:ok  02:ok  03:ok  04:ok  05:ok  06:ok  07:ok  08:ok  09:ok  10:ok  11:ok
   ```

   (count them with `grep -oE '[0-9]{2}:ok' | wc -l` → `11`).

5. Each of the 11 individual ROMs prints its own `Passed`:

   ```sh
   for f in test-roms/cpu_instrs/individual/*.gb; do
       ./target/release/gb-cli --headless --serial "$f" | grep -q Passed || echo "FAIL $f"
   done
   ```

   → no output (every ROM printed `Passed`; re-run on this tree, recorded in
   `.git/openloop-evidence/all-11-individuals-passed.txt`: `all-11 loop rc=0`).

6. With `--log`, each individual ROM's instruction log matches Gameboy Doctor's
   line for line (this clones and runs the MIT gameboy-doctor tool; a few
   minutes):

   ```sh
   ./checks/m7.sh
   ```

   → `m7: ok (11 logs matched gameboy-doctor)`. The doctor's own verdict is in
   `.git/openloop-evidence/m7.txt`, which ends
   `Your logs matched mine for all 7427500 lines - you passed the test ROM!`

## Outcome 2 — timing (`instr_timing`)

7. ```sh
   ./target/release/gb-cli --headless --serial test-roms/instr_timing/instr_timing.gb | tail -1
   ```

   → `Passed` (the ROM's own string; recorded in `.git/openloop-evidence/m6.txt`).

## Outcome 3 — graphics (dmg-acid2)

8. The headless screenshot, once drawn, is pixel-identical to the test's own
   reference picture:

   ```sh
   ./target/release/gb-cli --headless --frames 600 --screenshot /tmp/opencode/acid.png roms/dmg-acid2.gb
   python3 checks/png.py cmp /tmp/opencode/acid.png test-roms/reference-dmg.png
   ```

   → `identical`. The four shades are exactly `#000000`/`#555555`/`#AAAAAA`/
   `#FFFFFF` (`python3 checks/png.py shades /tmp/opencode/acid.png`; the
   recorded run's evidence is `.git/openloop-evidence/m3.png` vs `m3.ref.png`,
   judged `identical` by `checks/m3.sh`).

9. The same picture in your terminal:

   ```sh
   ./target/release/gb-cli roms/dmg-acid2.gb
   ```

   In a terminal of at least 160×73 you see the acid2 test picture (big white
   field with the acid circle and eyes, credit text at the top) and a status
   line naming `DMG-ACID2` and the keys. It should match
   `.git/openloop-evidence/m4.look.png` — that capture was judged against
   `reference-dmg.png` by `checks/lookgate.py` at 23040 of 23040 pixels
   (100.0%). Quit with `Esc` (step 11).

   In a smaller terminal the picture scales to fit, keeping the Game Boy's
   shape (1:1 at ≥160×73; an 80×40 window draws an 80×72 GB-pixel picture).
   Only a terminal that cannot draw at all (no size, or under 1×2) gives one
   line, e.g. `terminal too small: needs 1x2, got 0x0` — not a broken picture.

## Outcome 4 — a real game (Libbet and the Magic Floor)

10. Play it:

    ```sh
    ./target/release/gb-cli roms/libbet.gb
    ```

    - After ~7 s of self-advancing boot text you reach the title screen; the
      status line shows `LIBBET` and the keys.
    - Press `Enter` (Start): the tutorial floor "Closet" — dithered walls,
      white room, the marble, HUD `0 Combo 0% 0/04` (capture:
      `.git/openloop-evidence/m8.rest.png`).
    - Press an arrow key: the marble rolls and lays a track; the HUD ticks up
      (`.git/openloop-evidence/m8.roll.png`, HUD `25% 1/04`). Note: the floor
      layout is randomised per playthrough by the game itself
      (`RANDOMIZE_SEED`), so on some floors a direction is an invalid move and
      nothing happens — that is the game, not the emulator (keys are delivered;
      NOTES.md [m10-regression] settled this with in-emulator logging). Try the
      other arrows, or reset for a new floor.
    - `X` + an arrow = Jump (A + Control Pad, per the game's README). On the
      tutorial Closet there are no holes, so every jump is an invalid move and
      the frame does not change — by game design (`checks/m8.sh` records the
      same; jump works as a combo, its pixels are not gated here).
    - Reset combo: hold `X` + `Z` + `Backspace` + `Enter` (A+B+Select+Start)
      together for a moment — you are back at the title screen
      (`.git/openloop-evidence/m8.reset.png`, identical to `m8.title.png`;
      gate in `checks/m8.sh`).
    - The automated play test of exactly this sequence is `./checks/m8.sh` →
      `play: 18 steps passed / lookshape: ok (160x144 frame, 1 shape(s) >= 64 rows) / m8: ok`.

## Quit

11. Press `Esc` (or `q`): gb-cli exits and leaves the terminal exactly as it
    was (no flicker, shell prompt answers — the play tests end every run with
    `key Escape` + `ended` and rc 0).

## Error rules (one line, exit 1, never a panic)

12. ```sh
    ./target/release/gb-cli /no/such.gb; echo $?
    ```

    → `gb-cli: cannot read /no/such.gb: No such file or directory (os error 2)`
    then `1`. The same one-line-plus-`1` for a file too small to be a
    cartridge (`./target/release/gb-cli test-roms/too-small.gb` →
    `gb-cli: not a supported cartridge (test-roms/too-small.gb): TooSmall`)
    and an unsupported cartridge type (`... test-roms/unsupported-type.gb` →
    `gb-cli: not a supported cartridge (test-roms/unsupported-type.gb):
    Unsupported(8)`). Never a panic.
