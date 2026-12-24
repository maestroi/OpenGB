# Wiki index

- [[Terminal Graphics]] — T3, kitty APC G, sixel, iTerm2 inline images, DA1 level 4, Feature Reporting, half-block fallback, T2 integer scale
- [[Loop Resets and Orphaned Checks]] — notes-only resets, orphaned landing commits, `git show <orphan>:path` recovery, checks/t4_ux.py missing 23×
- [[Rename gb-cli to opengb]] — M1a rename, opengb_name test, CARGO_BIN_EXE, gb_cli crate
- [[Acceptance Checks]] — acceptance-m1..m10.sh, fetch-mooneye/run-mooneye helpers, Mooneye Fibonacci protocol, mem_timing pass text, MBC3 synthetic ROMs, M7/M8 play legs
- [[Terminal Layout]] — integer scale s in {1,2,4,8}, darkest-block resample, 100x40 80x36, Libbet fade f51, STAT mode timing
- [[Dmg Acid2]] — static single reference image, LYC handler loop $021C–$02DF, no second scene; "animate" check premise false
- [[MBC5 Names]] — $0147 $19–$1E names (MBC5, +RAM, +RAM+BATTERY, +RUMBLE variants), type_name(), M3a MBC3 naming deferred
- [[MBC3 Names]] — $0147 $0F–$13 names (acceptance-m3, TIMER dropped), kind_of range, headless no-panic
- [[MBC1 Banking]] — secondary register gated by physical ROM/RAM size, mode 0/1, ram_64kb 8 KiB single-bank RAM
- [[MBC3 Banking]] — 7-bit ROM bank 0→1, RAM/Timer enable gates RTC, $4000–$5FFF RAM $00–$07 / RTC $08–$0C, $00→$01 latch, never ticks
- [[Timer]] — DIV high byte of system counter, TIMA falling-edge of TAC-selected bit 9/3/5/7, DIV/TAC write ticks, overflow reload delay, cycle-A cancel / cycle-B overwrite
- [[DMA and Interrupts]] — EI delay one instruction (2nd EI no restart), DI cancels pending EI, split-push dispatch re-checks IE (ie_push), IF $E0 mask (log mode raw), OAM DMA 160 M-cycles, $FE/$FF sources read WRAM mirror, modes 2/3 blocking, per-step CPU/PPU phase lock (di_timing-GS)
- [[Battery Saves]] — M5 .sav beside ROM, +BATTERY $0147 codes, $0149 sizes, byte-for-byte cart_ram, wrong-size one warning + fresh, battery.rs only .sav I/O
- [[Pause]] — M6a p pauses/resumes, Gb::step skipped while paused, status line PAUSED + p: pause, draw paused flag
- [[Tobu Tobu Girl]] — tobu.gb sha1, TOBU MBC1+RAM+BATTERY 256 KiB, Tangram Games MIT/CC BY 4.0, M7a info_tobu
- [[Headless Input Replay]] — --input, parse_input_script, set_buttons, deterministic headless replay, BTN_* mask
- [[Dev Profile Speed]] — [profile.dev] opt-level = 2, debug tobu_dash 93.53s→11.02s, verify.sh 2m27s

- [[Info Errors]] — --info missing/TooSmall/Unsupported(8), die() one-line rc=1, M9a-0 diagnosis
- [[State of M7]] — read first for M7: what all its attempts show together (rewritten by the loop)
- [[Renegade Rush]] — RENEGADERUSH MBC5+RAM+BATTERY 64 KiB, two-Start entry, menu draws stored score, --input move/save legs
- [[Save States]] — goal 3, --save-state/--load-state, OGBS file format, payload fields, refusals (another game / cut-off), atomic write, battery RAM in state, split==whole exactness
- [[CI Billing Failure]] — goal-3 branch CI red = account billing ("job was not started"), runs 7-8s no steps, g3-m1.sh suspect ruled out on fresh clone, openloop ci needs a person's billing fix
- [[CGB Colour]] — M4a: $0143 bit 7 colour flag (cpu_instrs/libbet are $80 → boot CGB), cgb-acid2 static picture == reference.png, STOP-not-HALT (8200-cycle pause then resume), expand5 formula, state v3, terminal colour still grey; M4b: interrupt_time both speeds pass, state read-back (ROM never uses serial)
- [[Geometrix]] — geometrix.gbc ($0143=$80, MBC5+RAM+BATTERY), boots CGB, title/play palettes match the two upper screenshots.png pictures, arrows/X/Enter work headless, title HALT loop is the game's own (pc=$007B), g3-m5
- [[Mooneye Boot Regs]] — M4c premise false: boot_regs-cgb asserts CGB-compat boot values (A=$11,D=$00,E=$08,L=$7C) on a $0143=0 ROM whose header is identical to boot_regs-dmgABC's (asserts A=$01,C=$13,E=$D8,L=$4D); mutually exclusive, GOAL pins both sides
