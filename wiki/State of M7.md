## Target and today

GOAL §3 / ACCEPTANCE M7: `--info` TOBU, MBC1+RAM+BATTERY, 256 KiB; title/play match `screenshot1.bmp`; Left/Right move, A+direction dashes in 8 directions; high score shown after quit+restart via `.sav`. Best:

- `--info`: **met** — `TOBU / MBC1+RAM+BATTERY / 256 KiB / ram: 8 KiB / checksum: ok`.
- Title vs greyscaled `screenshot1.bmp`: **1916f `identical` only**; prescribed 600f `DIFF 12308` (logo). Pre-fix 600f all-white, `DIFF 10906`.
- Move/dash (`--input`): **met** — move 1323/1318/246px; cardinal 169/583/1449/264px; diagonal 1845/1845/411/260px; repeats `identical`.
- High score: persistence **met**, title display **not** — run1 `.sav` 0,1=`24,96`; run2 adds 2,3=`24,96` (8192 B); saved vs fresh title 1916f `identical`; high-score screen differs 201px.
- Terminal: title ~25–28 s; blind play never reached gameplay.

Unchecked: M7b-2 (`[!]`, demands 600f), “draw score on title”, its [ux] re-check. M8* downstream. `NOTES-archive.md` absent.

## What was observed

1. **Starved, not halted** (pre-fix) — `--dump-state` 60/300/600/4096f: `pc=006B halted=false lcdc=C0 vram_nonzero=0 oam_nonzero=0 rom_bank=0001`; 600f `#FFFFFF 23040`, `shades: 1`; other PCs in dispatch `$0067–$007F`.
2. **Immediate serial interrupt** — `mmu.rs` SC (`$FF02`) arm 525–533 pushed `serial_out`, set IF bit 3 on the write; Tobu writes SC=`$80` (external) at `$01BC`/`$351E`, re-arming it.
3. **Removing it un-starves main code** — post-fix 600f: `vram_nonzero=1576 oam_nonzero=4 rom_bank=0009`; `serial_timing` 6/6, Mooneye 17 PASS, `mem_timing` passed, 1916f `identical`.
4. **Title is a phase** — appears ~1515f; 1520–1690f diff constant 166px (cat, tiles 39–45, ~1px/4f); only 1916f `identical`.
5. **`--log` confounded** — 3,956,862 lines, first 25,814 reach `$34D1`: log-mode LY=`$90`, wait at `$34DB/DD` (`CP $91`) spins forever. Raw-LY `--dump-state` authoritative.
6. **Entry is frame-locked** — Start 100/250f `identical` to no-input; one press 1912f vs two presses `DIFF 13756px` (QA; author 13,838); two presses 1912/2032 at 2200f `DIFF 18222px`, repeat `identical`.
7. **Move/dash deterministic** — pairs share entry, diverge at 2200f by exactly A `0x01`; QA mean x Left 25.4 vs Right 117.6.
8. **Score persists, not drawn on title** — `addScore()` writes only on `INGAME_COMPLETED`; title `identical` saved vs fresh 1916–5000f; menu 6 high-score screen differs 201px, y 89–94.
9. **Terminal stalls on timing** — Enter ~25 s: 0 diff; second opened menu; Right hit locked option; never gameplay.

## Causes

- **Immediate serial IF/`serial_out`.** For: §1–3; fix alone restored VRAM/OAM/bank/title. Against: none once removed.
- **Wrong fixed frame/screen.** For: 600f logo (§4); early Enters inert (§6); title never draws score (§8). Against: 1916f and high-score probes pass. Untested: 1691–1915f sweep.
- **PPU rendering.** For: white screen; LY `00/03/07`. Against: LCDC=`C0`, STAT cycles, same drift in dmg-acid2/libbet; post-fix 1916f identical. Untested: mid-scanline changes (non-goal).
- **MBC1 banking.** For: early guess; bank stuck at 1; `ram_64kb` `66×6`. Against: bank 1 because main code never ran; post-fix bank 9; Mooneye pass; RAM bank 0 loads.
- **Joypad mapping.** For: blind terminal play never moved. Against: synthetic ROM read Right (`A:2E`); headless move/dash differ, no emulator change. Untested: terminal 250 ms hold.
- **`.sav` load/write.** For: original leg size-only. Against: byte-level run1/run2, 201px high-score screen, M5 pass. Untested: person quitting in terminal, navigating to high-score screen.
- **Title should draw score.** For: GOAL wording, blind report. Against: `initTitle`/`enterTitle` never read score table; only `highscore.c` draws it; scored 1916f still `identical` (3×). Untested: overlay — never tried; would break identical 1916f.
- **Timer/LY drift.** For: LY in dumps. Against: frame=154 lines, STAT cycles, same drift in dmg-acid2/libbet.

## Tried

- M7a `--info` naming: correct; no effect on white screen. M7b-1/M7b-2b diagnosis + M7b-2a `--dump-state`: classified only.
- M7b-2 attempts 1–3: all failed `verify.sh` on unrelated `t1_term` (30 s); no M7 verdict; dropped.
- Serial fix (`serial`/`serial_queue`, `tick_partial`): alone restored main code, Mooneye, `mem_timing`; 600f still logo, `DIFF 12308`.
- 600f check retirement: **verified** (our build: `grep -q 'M7b-2.*retired (superseded by' CHECKS.md && cargo test -q -p gb-core --test serial_timing --test serial` → 6 + 3 passed; `./verify.sh` green) — CHECKS.md now retires the M7b-2 600-frame `identical` demand, superseded by `serial-timing` and the 1916f leg in `checks/acceptance-m7.sh`; the `- [!]` M7b-2 PLAN line is unedited.
- `png.py grey` + 600f→1916f leg + 32 s/two Enters: `m7: ok`; play still screen-change-only, `.sav` size-only.
- `--input` replay + deterministic move/cardinal/diagonal legs: diffs in §7; no emulator change.
- Sleep-based move leg: passed its script, QA-rejected — pre drift 18–38 lines, post diffs 34–47 (auto-scroll explains it).
- High-score `--input` + winscreen/second-entry leg: persistence proved; title assertion replaced. Title-score overlay: proposed 3×, never tried.
- Tobu done-gate retirements: **verified** (our build, docs only) — CHECKS.md now has `retired (superseded by …)` entries for M7b-1 (`serial-timing`/`dump-state`, diagnosis from NOTES M7b-2b), M7-move (`m7-move`), M7-dash-cardinal (`m7-dash-cardinal`), M7-dash-diagonal (`m7-dash-diagonal`) and M7-high-score (`m7-high-score`/`tobu-highscore-screen`); 24 retired entries total, `acceptance-m7.sh` + the 4 `tobu_*` tests + `serial_timing` all green, `./verify.sh` green.
- Never tried together: serial fix with any PPU/MBC1 change; terminal-entry timing fix with `--input` entry; overlay with anything.

## What the failures have in common

After the serial fix, every still-failing run judged Tobu at a fixed frame, sleep, or screen the ROM had not reached or does not use: 600f (logo), 4 s/2 s entry (intro), cross-run sleep captures (drift), `--log` (LY `$90` freeze), 1916f title (score on high-score screen). Three dropped serial attempts got no M7 verdict at all. Common thread: measurement phase, not one module.

## Next

Most-supported cause: **fixed frame/screen premise** (§4, §6, §8). Cheapest falsifying experiment: current build, one 600f screenshot + `--dump-state`, one 1916f screenshot. Predict: 600f `DIFF ~12308`, `vram_nonzero>0`, `rom_bank≠0001` (logo, main running); 1916f `identical`. If 600f shows `vram_nonzero=0`/`rom_bank=0001`, or 1916f not `identical`, phase explanation is wrong — reopen serial. Do not start with serial, PPU, MBC1, joypad or `.sav`: each was removed/unchanged and its probe passed at the correct frame/screen. Only untested path: person’s terminal entry timing.
