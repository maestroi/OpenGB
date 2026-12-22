# TRY-IT.md — check this goal yourself

`opengb` is a Game Boy (DMG) emulator you play in your terminal. This
guide walks through every outcome in GOAL.md's "Success looks like",
one numbered step at a time. Every expected output below was produced
by a real run on this tree — the checks in `checks/` (cited by name
after each step) and runs I re-did fresh on 2026-12-22 for this guide.
Where a screenshot is the evidence, the file in
`.git/openloop-evidence/` is named.

**What you need:** a terminal (use at least 160 columns by 80 rows for
the terminal steps, so the picture draws 1:1 and the status line fits),
Rust (rustc/cargo — this repo is built with 1.100.1), and network
access for steps 2 and 12–13 (downloads the freely-available test ROMs;
they are never committed).

## Install and build

1. Build from source, the README's path:

   ```sh
   cargo build --release
   ```

   You should end with a line like
   `Finished \`release\` profile [optimized] target(s) in 6.32s` and the
   binary lands in `target/release/opengb`. Confirm it:

   ```sh
   ./target/release/opengb --version
   ```

   → `opengb 0.2.0` (the version in the root `Cargo.toml`).

2. Download Blargg's test ROMs and dmg-acid2's reference picture into
   the git-ignored `test-roms/` folder (sha1-verified), and unpack the
   Mooneye suite the same way:

   ```sh
   ./checks/fetch-test-roms.sh
   ./checks/fetch-mooneye.sh
   ```

   → `test-roms: fetched and sha1-verified into test-roms/` and
   `mooneye: fetched and sha1-verified into test-roms/` on a first run;
   a re-run of the Mooneye fetch prints
   `mooneye: already unpacked at test-roms/mooneye`.

## Outcome 1 — cartridges: `--info`, MBC1 / MBC3 / MBC5

3. Print the headers of the committed and fetched ROMs:

   ```sh
   ./target/release/opengb --info roms/dmg-acid2.gb
   ./target/release/opengb --info test-roms/cpu_instrs/cpu_instrs.gb
   ./target/release/opengb --info roms/tobu.gb
   ./target/release/opengb --info test-roms/RenegadeRush.gb
   ```

   → exactly (rc 0):

   ```text
   title: DMG-ACID2
   type: ROM ONLY
   rom: 32 KiB
   ram: 0 KiB
   checksum: ok
   ```

   The second prints `title: CPU_INSTRS` / `type: MBC1` / `rom: 64 KiB`
   / `ram: 0 KiB`, the third `title: TOBU` /
   `type: MBC1+RAM+BATTERY` / `rom: 256 KiB` / `ram: 8 KiB`, and the
   fourth `title: RENEGADERUSH` / `type: MBC5+RAM+BATTERY` /
   `rom: 64 KiB` / `ram: 8 KiB` — all four end `checksum: ok`.
   (Re-run fresh for this guide; sources:
   `checks/acceptance-m2.sh` and `checks/acceptance-m8.sh` for the
   `MBC5` / `MBC5+RAM+BATTERY` names.)

4. MBC3 names need a header-patched ROM (no MBC3 ROM ships with the
   Mooneye zip), so use the check that builds them:

   ```sh
   ./checks/acceptance-m3.sh
   ```

   → `m3: ok` (its 8 `mbc3` unit tests pass first). Inside it,
   `$0F` and `$13` headers print `type: MBC3+RAM+BATTERY` and `$10`
   prints `type: MBC3+RAM`, and a headless run of an MBC3 ROM exits
   without a panic. The MBC3 clock registers are not emulated — they
   hold what was written and never tick.

5. Run every Mooneye MBC1 and MBC5 ROM headless (the `multicart_rom_8Mb`
   ROM is the one GOAL.md excludes):

   ```sh
   ./checks/acceptance-m2.sh
   ```

   → `m2: ok`. A single ROM by hand shows what that means — a passing
   Mooneye test sends the Fibonacci bytes 3, 5, 8, 13, 21, 34 over the
   serial port:

   ```sh
   ./checks/run-mooneye.sh test-roms/mooneye/emulator-only/mbc5/rom_1Mb.gb
   ```

   → `PASS test-roms/mooneye/emulator-only/mbc5/rom_1Mb.gb`.

## Outcome 2 — timing: `mem_timing`, Mooneye timer / DMA / interrupts

6. Blargg's `mem_timing` (fetched from its REFERENCES.md URL by the
   check when missing):

   ```sh
   ./checks/acceptance-m4.sh
   ```

   → `m4: ok`. Directly, the serial report is:

   ```sh
   ./target/release/opengb --headless --serial test-roms/mem_timing.gb
   ```

   →

   ```text
   mem_timing

   01:ok  02:ok  03:ok

   Passed all tests
   ```

   (Re-run fresh for this guide; source: `checks/acceptance-m4.sh`.)

7. Every Mooneye timer ROM, then the named DMA and interrupt
   acceptance ROMs (the same find list CI runs):

   ```sh
   ./checks/run-mooneye.sh test-roms/mooneye/acceptance/timer/*.gb
   ./checks/run-mooneye.sh $(find test-roms/mooneye -type f \( \
     -name 'basic.gb' -o -name 'reg_read.gb' -o -name 'sources-GS.gb' -o \
     -name 'ie_push.gb' -o -name 'if_ie_registers.gb' -o -name 'intr_timing.gb' -o \
     -name 'ei_sequence.gb' -o -name 'ei_timing.gb' -o -name 'di_timing-GS.gb' -o \
     -name 'halt_ime0_ei.gb' -o -name 'halt_ime1_timing.gb' -o -name 'rapid_di_ei.gb' -o \
     -name 'div_timing.gb' -o -name 'boot_regs-dmgABC.gb' \) | sort)
   ```

   → `PASS …` for all 13 timer ROMs and all 14 named ROMs (re-run
   fresh for this guide; CI runs the second command in
   `.github/workflows/ci.yml`).

8. The legacy Blargg suites still pass:

   ```sh
   ./target/release/opengb --headless --serial test-roms/cpu_instrs/cpu_instrs.gb | tail -1
   ```

   → `Passed all tests`, above it the marker line
   `01:ok  02:ok  03:ok  04:ok  05:ok  06:ok  07:ok  08:ok  09:ok  10:ok  11:ok`.
   Each of the 11 individual ROMs prints its own `Passed`:

   ```sh
   for f in test-roms/cpu_instrs/individual/*.gb; do
       ./target/release/opengb --headless --serial "$f" | grep -q Passed || echo "FAIL $f"
   done
   ```

   → no output. And:

   ```sh
   ./target/release/opengb --headless --serial test-roms/instr_timing/instr_timing.gb | tail -1
   ```

   → `Passed`. (Re-run fresh for this guide; source:
   `checks/acceptance-m9.sh`.)

## Outcome 3 — graphics (dmg-acid2), and the terminal picture

9. The headless screenshot at 600 frames is pixel-identical to the
   test's own reference picture:

   ```sh
   ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/acid.png roms/dmg-acid2.gb
   python3 checks/png.py cmp /tmp/opencode/acid.png test-roms/reference-dmg.png
   ```

   → `identical`. The four shades are exactly
   `#000000`/`#555555`/`#AAAAAA`/`#FFFFFF`
   (`python3 checks/png.py shades /tmp/opencode/acid.png` prints
   `shades: 4`). Evidence: `.git/openloop-evidence/acceptance-m1.png`
   vs `acceptance-m1.ref.png` (source: `checks/acceptance-m1.sh`).

10. The same picture in your terminal:

    ```sh
    ./target/release/opengb roms/libbet.gb
    ```

    You see the game picture and a status line naming `LIBBET` and the
    keys, e.g. `LIBBET arrows: d-pad X: A Z: B Enter: Start Backspace:
    Select Esc/q: quit p: pause`. In a terminal that speaks kitty
    graphics, sixel or iTerm2 inline images the picture is real pixels
    at a whole-number scale; otherwise it is half-block characters
    (two Game Boy rows per terminal row), 1:1 at ≥160×73. Quit with
    `q` for now (step 17 is the full quit story).

## Pause and battery saves

11. Pause with `p` (use the same `opengb roms/libbet.gb` run):

    - Wait until the status line shows `LIBBET … p: pause`, then press
      `p`. The status line now ends `… p: pause PAUSED` and the picture
      is unchanged.
    - Press `p` again: `PAUSED` disappears and the game resumes.

    The automated form, which also proves the picture's first 72 rows
    are byte-identical while paused, is `checks/acceptance-m6.sh`
    (→ `m6: ok`); re-run fresh for this guide with `openloop play
    --size 160x80`, it printed `play: 11 steps passed` and the paused
    capture's line 73 was
    `LIBBET arrows: d-pad X: A Z: B Enter: Start Backspace: Select Esc/q: quit p: pause PAUSED`.

12. Battery saves survive a restart. Work on a scratch copy so the
    committed ROMs are untouched:

    ```sh
    mkdir -p /tmp/opencode/m5
    cp test-roms/RenegadeRush.gb /tmp/opencode/m5/renegade.gb
    rm -f /tmp/opencode/m5/renegade.sav
    ./target/release/opengb --headless --frames 120 /tmp/opencode/m5/renegade.gb
    stat -c%s /tmp/opencode/m5/renegade.sav
    ```

    → `8192` (header `$0149 = $02` = 8 KiB, written beside the ROM).
    A wrong-size save gives one warning line and a fresh cartridge,
    never a panic:

    ```sh
    head -c 100 /dev/zero > /tmp/opencode/m5/renegade.sav
    ./target/release/opengb --headless --frames 60 /tmp/opencode/m5/renegade.gb
    ```

    → `opengb: warning: /tmp/opencode/m5/renegade.sav is 100 bytes,
    want 8192 for this cartridge — starting with a fresh cartridge`
    (the path is your scratch copy's), exit 0, and the `.sav` is
    rewritten at 8192 bytes. A non-battery ROM (`roms/dmg-acid2.gb`
    copied the same way) writes no `.sav` at all. The full check,
    including a 32 KiB patched ROM, is `./checks/acceptance-m5.sh`
    (→ `m5: ok`); the warning and sizes above were re-run fresh for
    this guide.

## Outcome 4 — Tobu Tobu Girl (`MBC1+RAM+BATTERY`)

13. Its title screen matches the reference (the reference phase is
    frame 1916 — the title appears around frame 1515):

    ```sh
    curl -fsSL -o /tmp/opencode/tobu-ref.bmp https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/screenshot1.bmp
    ./target/release/opengb --headless --frames 1916 --screenshot /tmp/opencode/tobu.png roms/tobu.gb
    python3 -c "from PIL import Image; Image.open('/tmp/opencode/tobu-ref.bmp').convert('RGB').save('/tmp/opencode/tobu-ref.png')"
    python3 checks/png.py grey /tmp/opencode/tobu-ref.png /tmp/opencode/tobu-ref-grey.png
    python3 checks/png.py cmp /tmp/opencode/tobu.png /tmp/opencode/tobu-ref-grey.png
    ```

    → `identical` (re-run fresh for this guide; evidence:
    `.git/openloop-evidence/acceptance-m7.png` vs
    `acceptance-m7.ref-grey.png`; source: `checks/acceptance-m7.sh`).

    To play it in the terminal, wait through the intro (about 32 s) to
    the title, press `Enter` (Start), wait about 2 s, press `Enter`
    again to enter the level. Then the arrow keys move (Left/Right
    run; the world auto-scrolls), and `X` (A) held with a direction
    dashes that way — in all eight directions. The deterministic
    proof that movement and dashing work, without waiting on timing,
    is the `--input` replay: `checks/tobu-move-control.input` and
    `checks/tobu-move-left.input` differ only at frame 2200 (no
    direction vs Left `0x20`), and a 2260-frame run of each gives
    `DIFF 1323 pixels` between control and Left (re-run fresh for this
    guide; the dash pairs differ from their controls by exactly the
    `X` bit `0x01`). `./checks/acceptance-m7.sh` runs all of this —
    move, dash in the four cardinal and four diagonal directions, and
    the high-score leg — and ends `m7: ok`.

    A high score survives a restart in the `.sav`: completing level 1
    writes the score table into the `.sav`, and a second run from that
    `.sav` adds a second entry (the check proves it by the winscreen
    plus the second table entry — the title screen itself never draws
    the score table, fresh vs scored titles are pixel-identical by
    game design). The in-game high-score screen does draw the stored
    scores.

## Outcome 5 — Renegade Rush (`MBC5+RAM+BATTERY`)

14. Its title screen matches the reference (that reference is a 2×
    upscale, so it is downscaled first):

    ```sh
    curl -fsSL -o /tmp/opencode/ren-title.png https://raw.githubusercontent.com/QuinnPainter/Renegade-Rush/main/screenshots/title.png
    ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/ren.png test-roms/RenegadeRush.gb
    python3 checks/png.py down2 /tmp/opencode/ren-title.png /tmp/opencode/ren-title-160.png
    python3 checks/png.py cmp /tmp/opencode/ren.png /tmp/opencode/ren-title-160.png
    ```

    → `down2: 320x288 -> 160x144` then `identical` (re-run fresh for
    this guide; evidence: `.git/openloop-evidence/acceptance-m8.png`
    vs `acceptance-m8.ref160.png`; source:
    `checks/acceptance-m8.sh`).

    To play it, press `Enter` (Start) to get to the menu, `Enter`
    again to start a game, then use the arrow keys to move. The
    deterministic proof is again `--input`: `renegade-move-none.input`
    (Start at frames 100 and 600) vs `renegade-move-left.input`
    (Left `0x20` held from frame 700) at 900 frames gives
    `DIFF 570 pixels` (re-run fresh for this guide). What it saves
    survives a restart: a 6000-frame run writes an 8192-byte `.sav`
    (different from a fresh one), and the one-Start menu from that
    scored `.sav` differs from the fresh menu by `188 pixels` (re-run
    fresh for this guide; source: `checks/acceptance-m8.sh`, which
    ends `m8: ok`).

## `--log`, `--dump-state` and `--input`

15. `--log` writes one Gameboy Doctor line per instruction:

    ```sh
    ./target/release/opengb --headless --frames 60 --log /tmp/opencode/m9c.log roms/dmg-acid2.gb
    head -1 /tmp/opencode/m9c.log
    ```

    → `A:01 F:B0 B:00 C:13 D:00 E:D8 H:01 L:4D SP:FFFE PC:0100 PCMEM:00,C3,50,01`
    (re-run fresh for this guide; the full Gameboy Doctor match for
    all 11 individual `cpu_instrs` ROMs is `checks/acceptance-m9.sh`
    → `m9: ok`).

    `--dump-state` reports where the console is after the frames:

    ```sh
    ./target/release/opengb --headless --frames 60 --dump-state /tmp/opencode/state.txt roms/dmg-acid2.gb
    head -5 /tmp/opencode/state.txt
    ```

    → `pc=021D`, `halted=true`, `ime=true`, `lcdc=D3`, `ly=00`
    (re-run fresh for this guide). `--input` (headless only) takes
    `<frame> <0xMASK>` lines, each mask held until the next line —
    e.g. `checks/tobu-move-control.input` is `1912 0x08` (Start),
    `1942 0x00`, `2032 0x08`, `2062 0x00`. `--help` lists all of
    these flags.

## Errors (one line, exit 1, never a panic)

16. Make the two bad fixtures the checks use, then try them:

    ```sh
    python3 -c "data=bytearray(open('roms/dmg-acid2.gb','rb').read()); data[0x147]=0x08; open('test-roms/unsupported-type.gb','wb').write(data)"
    head -c 100 roms/dmg-acid2.gb > test-roms/too-small.gb
    ./target/release/opengb --info /no/such.gb; echo $?
    ./target/release/opengb --info test-roms/too-small.gb; echo $?
    ./target/release/opengb --info test-roms/unsupported-type.gb; echo $?
    ```

    →

    ```text
    opengb: cannot read /no/such.gb: No such file or directory (os error 2)
    1
    opengb: not a supported cartridge (test-roms/too-small.gb): TooSmall
    1
    opengb: not a supported cartridge (test-roms/unsupported-type.gb): Unsupported(8)
    1
    ```

    (Re-run fresh for this guide; source: `checks/acceptance-m9.sh`.)

## Quit

17. Press `Esc` or `q`: the game ends and `opengb` exits, leaving the
    terminal exactly as it was (alternate screen left, raw mode off —
    the shell prompt answers again). The play tests end every run
    this way and exit 0.
