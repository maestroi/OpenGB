# Goal
OpenGB (`opengb`), the terminal Game Boy emulator, gains save states, then plays Game Boy Color games in colour, and shows a list of games when it is started without one. Played in the terminal over SSH as before.

## How a person uses it
- **Save states**: in a game, `F5` saves this exact moment and `F9` goes back to it, as often as wanted, also after quitting and starting the game again. The status line confirms it (`STATE SAVED`, `STATE LOADED`) for about two seconds, or says `NO STATE` when there is nothing to load. There is one state per game, in `<ROM name>.state` next to the ROM; `F5` replaces it.
- `opengb --load-state FILE ROM` starts the game at that moment, in the terminal and with `--headless`. `--headless --save-state FILE` writes a state when the run ends. With both, a run continues where an earlier one stopped; `--frames` and the frame numbers of `--input` count from the loaded moment.
- **Colour**: `opengb ucity.gbc` plays in colour, with the same keys, saves and pause as every game. A game made for both the grey and the colour Game Boy plays in colour. A game made only for the grey one looks exactly as it did before, in the four greys.
- **Game list**: `opengb` alone lists the `.gb` and `.gbc` files of the current folder, `opengb FOLDER` those of that folder: file name and cartridge title, sorted by name. Up/Down choose, `Enter` starts the game, `Esc` or `q` quits. Without any game in the folder it prints one line saying so and exits with code 1; the same when it is not run in a terminal.
- The status line and `--help` list every key, `F5`, `F9` and `p` included. Everything else works as the last goal left it.

## Success looks like
In this order; each step is worth having without the next one.
1. **A state is exact**: for Tobu Tobu Girl, Renegade Rush and Libbet, a headless run of 600 frames, and a run of 300 frames saved and continued for 300 more in a new process with the same input, end with the same picture, the same `--dump-state` report, and the same `--log` lines for the second half.
2. **A person can use states**: in Tobu Tobu Girl, `F5` in the middle of a level, play on, `F9` returns to that moment; the same after quitting and starting again with `F9`.
3. **A bad state does no harm**: a state of another game, a cut-off file, a file with changed bytes, or one from a version that wrote a different format gives one line saying what is wrong. In a game, that game simply goes on; with `--load-state`, exit code 1. Never a panic, never a half-loaded game.
4. **Colour hardware**: the headless picture of `cgb-acid2.gbc` is identical to its reference picture, pixel for pixel in colour; Blargg's `interrupt_time.gb` (normal and double speed) and Mooneye's `misc/boot_regs-cgb` pass. The dmg-acid2 picture and all test ROMs of the earlier goals still pass.
5. **Geometrix** (runs on both consoles): starts, its title and play screens have the colours of the two upper pictures in its `screenshots.png` in REFERENCES.md, and a person can play a round with the keyboard.
6. **µCity** (colour only): starts, looks like its screenshots in REFERENCES.md, and a person can start a city on a random map, build a road and a power plant from the build menu, save the city in the game, quit, start again and load it.
7. **States work in colour too**: outcome 1 holds for µCity and Geometrix.
8. **Game list**: a person in a folder with several games starts one from the list without typing its name.

## Facts about the target
- **A state holds everything that decides what happens next**: CPU registers, interrupt and halt state, all memory with the selected banks, cartridge registers and cartridge RAM, picture, timer, DMA and serial progress, and the colour registers. Loading one also brings back the cartridge RAM of that moment, so the `.sav` written on quitting is the restored one.
- **Which games are colour** (Pan Docs, "The Cartridge Header", $0143): $80 = works on both, $C0 = colour only; the hardware treats both the same, bit 7 decides. Without bit 7 the game is grey only.
- **Start values in colour mode** (Pan Docs, "Power-Up Sequence"): A=$11, F has only Z set, B=$00, C=$00, D=$FF, E=$56, H=$00, L=$0D, PC=$0100, SP=$FFFE. A game sees from A=$11 that it runs on a colour console; µCity refuses to play otherwise. In grey mode the start values stay as they are now.
- **Memory** (Pan Docs, "CGB Registers"): two 8 KB video memory banks ($FF4F bit 0; reads back with all other bits 1); 32 KB of work memory: bank 0 at $C000–$CFFF, banks 1–7 at $D000–$DFFF ($FF70 bits 0–2; writing 0 selects bank 1).
- **Colours** (Pan Docs, "Palettes"): 8 background and 8 object palettes of 4 colours, 2 bytes per colour, low byte first, 5 bits each for red, green and blue. $FF68/$FF69 for the background, $FF6A/$FF6B for objects: index, then data; index bit 7 moves the index on after each write, never after a read. Object colour 0 is transparent.
- **From 5 to 8 bits** (cgb-acid2 README): `(c << 3) | (c >> 2)` for each of red, green and blue. OpenGB uses this everywhere, with no other colour correction.
- **Background attributes** (Pan Docs, "Tile Maps"): video bank 1 at $9800–$9FFF holds one byte per map tile: bits 0–2 palette, bit 3 tile bank, bit 5 X flip, bit 6 Y flip, bit 7 priority. Object flags: bits 0–2 palette, bit 3 tile bank.
- **What is in front** (same page): background colour 0 never covers an object. Otherwise, with LCDC bit 0 clear, objects are always in front; with it set, the background covers the object when either the background's or the object's priority bit is set. Among objects, the one earlier in object memory is in front; in grey mode it is still the one with the smaller X.
- **Double speed** (Pan Docs, "CGB Registers", $FF4D): the game sets bit 0 and executes `STOP`; bit 7 then shows the current speed. CPU, timer, divider, serial and OAM DMA run twice as fast; the picture and video memory DMA do not. µCity switches to double speed at start.
- **Video memory DMA** (Pan Docs, "VDMA", $FF51–$FF55): source and destination with the low 4 bits ignored, length in blocks of 16 bytes minus 1. Bit 7 clear copies everything at once with the CPU paused; bit 7 set copies one block in each horizontal blank. Reading $FF55 gives what is left, $FF when done.
- **cgb-acid2** (Matt Currie, MIT; its README): "A simple line based renderer is sufficient"; double speed and work memory banks are not needed for it.
- **Blargg's `interrupt_time`** (its source): colour only; prints speed and cycles for each case: "Should take 13 cycles at either speed." It checks its own output. How it reports a pass: look it up by running it.
- **Mooneye `misc/boot_regs-cgb`**: in the zip the last goal already uses, same pass rule (3/5/8/13/21/34).
- **Geometrix** (AntonioND, GPL-3.0; its readme): "a very simple puzzle game in which the objective is to create rows or columns of 3 or more of the same geometric form." Game Boy pad moves the cursor, A swaps, B rotates the cursor, Start pauses: on the keyboard arrows, `X`, `Z`, `Enter`. Cartridge `GEOMETRIX`, $0143 = $80, MBC5+RAM+BATTERY, 32 KB ROM, 8 KB RAM. High scores of the modes Swap limit and Time limit are saved.
- **µCity** (AntonioND, code GPL-3.0, graphics and music CC BY-SA 4.0; its manual): "The aim of the game is to build a city." Select opens the build menu, Start the pause menu (save the city there), B held moves around the map without the cursor, A names what is under the cursor: on the keyboard `Backspace`, `Enter`, `Z`, `X`. "At some point, a red dot may appear on the screen and not let you do certain actions": the game is busy simulating; that is not a fault. Cartridge `MICROCITY`, $0143 = $C0, MBC5+RAM+BATTERY, 128 KB ROM, 128 KB RAM.

## Conventions
- State files are OpenGB's own format, with a format version in the file; another version's states need not load, they only have to be refused politely. A state is written so that a crash or a full disk never destroys the previous one.
- `--screenshot` writes a colour PNG for a colour game and the same grey PNG as before for a grey one. The terminal picture shows the same colours in kitty, iTerm, sixel and half-block mode.
- Keys unchanged; `F5` = save state, `F9` = load state.

## Done means
- CI also runs outcomes 1, 3, 4 and 7 headless, with the ROMs downloaded from their REFERENCES.md URLs.
- A new release (minor version bump) on a `v*` tag, with a CHANGELOG section listing save states, Game Boy Color and the game list.
- README explains save states, what they do to the `.sav`, colour games, the game list, and what is still missing.

## Non-goals
Sound (a later goal), several states per game, rewinding, states of other emulators, a choice between grey and colour for a game, the colours the real console invents for grey games, infrared, the MBC3 clock, rumble, pixel-exact mid-line effects, Super Game Boy, the boot ROM, a desktop window, searching or subfolders in the game list.

## Constraints
- Unchanged: Rust workspace `gb-core` (no I/O) + `opengb`, no unsafe, no emulation crates, written from scratch.
- Save states come first, complete, before any colour work, because a test that needs the middle of a game can then start there instead of replaying it from the title.
- `cgb-acid2.gbc` (MIT) may be committed in `roms/` with its credit in `roms/LICENSES.md`. Geometrix, µCity and the other test ROMs are downloaded at test time into a git-ignored folder, never committed.
- Never commit `.sav` or `.state` files, or build output.
