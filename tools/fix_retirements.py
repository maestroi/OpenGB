"""Rewrite the 12 gate-rejected CHECKS.md retirement entries into the
gate's required form: `- **<exact plan name>** retired (superseded by
`<one active check>`): <why>`. One-off, run once for the part-1
done-gate regression; kept under tools/ for audit."""
import pathlib

path = pathlib.Path(__file__).resolve().parent.parent / "CHECKS.md"
lines = path.read_text().splitlines(keepends=True)

def repl(prefix, new):
    hits = [i for i, l in enumerate(lines) if l.startswith(prefix)]
    assert len(hits) == 1, (prefix, hits)
    lines[hits[0]] = new + "\n"

repl("- **M7b-2 600-frame",
     "- **plan M7b-2 Rework serial transfer handling as a whole in `gb-core/src/mmu.rs` (`Mmu::write`/`Mmu` IO handling for $FF01 SB / $FF02 SC) ticked from `gb-core/src/gb.rs`'s per-step interleave, as diagnosed in M7b-2b** retired (superseded by `serial-timing`): the 600-frame `identical` demand is the wrong phase — wiki: State of M7 records \"1916f `identical` only; prescribed 600f `DIFF 12308` (logo)\" and the title appears ~1515f; the serial fix is pinned by `serial-timing` and the title is judged at 1916 frames in `checks/acceptance-m7.sh`.")

repl("- **M7b-1 Diagnose",
     "- **plan M7b-1 Diagnose the Tobu white title screen: NOTES.md records** retired (superseded by `serial-timing`): the diagnosis is already recorded in NOTES.md \"M7b-2b diagnosis\" — `--dump-state` at 60/300/600 frames shows `pc=006B … vram_nonzero=0 oam_nonzero=0` and the 600-frame screenshot is all-white, because `Mmu::write`'s SC ($FF02) arm set IF bit 3 and emitted `serial_out` on the SC write itself, so Tobu's external-clock SC=$80 writes starved the CPU before main code ran; the fix is pinned by `serial-timing`.")

repl("- **M7-move `openloop play`",
     "- **plan M7-move Tobu Left/Right move: keep the existing 1916-frame `** retired (superseded by `m7-move`): the sleep-based leg passed on a correct build for the wrong reason — pre captures already drifted 18–38 diff lines across runs from auto-scroll/frame drift (NOTES.md [M7-move]). `m7-move` uses deterministic `--input` replays from the same frame, requires a repeated control run to be `identical`, and requires all three pairwise diffs via independent `checks/png.py`.")

repl("- **M7-dash-cardinal `openloop play`",
     "- **plan M7-dash-cardinal Tobu dash in 4 cardinal directions: extend** retired (superseded by `m7-dash-cardinal`): sleep-based terminal captures drift in phase, so a screen change after a tap cannot isolate the dash. `m7-dash-cardinal` diverges paired `--input` runs at frame 2200 by exactly the A bit `0x01` (Tobu's `KEY_DASH`), requires a repeated control `identical`, and every dash differing from its paired control via independent `checks/png.py`.")

repl("- **M7-dash-diagonal `openloop play`",
     "- **plan M7-dash-diagonal Tobu dash in 4 diagonal directions: extend** retired (superseded by `m7-dash-diagonal`): sleep-based terminal captures drift in phase, so they cannot isolate a diagonal dash from auto-scroll. `m7-dash-diagonal` diverges paired `--input` runs at frame 2200 by exactly the A bit `0x01`, requires a repeated control `identical`, and every dash differing from its paired control via independent `checks/png.py`.")

repl("- **M7-high-score size-only",
     "- **plan M7-high-score Tobu high score survives quit and restart: rep** retired (superseded by `m7-high-score`): a size-only `.sav` proves nothing about a score (`addScore` writes the cart-RAM score table only on `INGAME_COMPLETED`), and a 1916-frame title diff can never happen on a correct build — `initTitle`/`enterTitle` read no score table (game source, wiki: Tobu Tobu Girl). `m7-high-score` completes level 1 with `checks/tobu-highscore.input` (6200 frames) and replays it from that `.sav` to add a second entry, judged on the winscreen plus the second table entry.")

repl("- **M3b `cargo run",
     "- **plan M3b The PPU draws acid2's picture: real tiles and shades app** retired (superseded by `ppu-reference`): GOAL.md says \"The command is now `opengb` … `gb-cli` is not kept as a second name\", so the `gb-cli` crate form cannot run; `ppu-reference` runs `opengb` 600 frames on `roms/dmg-acid2.gb` and requires an exact `checks/png.py cmp` against `test-roms/reference-dmg.png`, strictly stronger than a 60-frame non-blank check.")

repl("- **M7a `cargo run",
     "- **plan M7a `--log FILE` writes Gameboy Doctor lines: one per execut** retired (superseded by `log-format`): GOAL.md says \"The command is now `opengb` … `gb-cli` is not kept as a second name\", so the `gb-cli` crate form cannot run; `log-format` (`cargo test -p opengb --test log_flag`) requires the first `--log` line to equal the documented post-boot state with PCMEM dumped independently from the ROM file, strictly stronger than a first-line regex.")

repl("- **T1 [ux] re-check",
     "- **plan (T1) [ux] re-check (T1): a tester follows the report's own s** retired (superseded by `t1-ux`): GOAL.md says \"The command is now `opengb` … `gb-cli` is not kept as a second name\", so the `gb-cli` release binary no longer exists; `t1-ux` (`python3 checks/t1_ux.py`) runs the same first-frame/keys/clean-exit scenario against the release `opengb` binary at all four reporter sizes and compares first frame and settled picture exactly against fresh headless references.")

repl("- **T2 scale-to-fit play leg",
     "- **plan (T2) scale-to-fit terminal picture (goal change — ACCEPTANCE** retired (superseded by `t2-sizes`): GOAL.md says \"The command is now `opengb` … `gb-cli` is not kept as a second name\", so the `gb-cli` release binary no longer exists; `t2-sizes` proves the same 80x40 picture (and the other reporter sizes) pixel-exact against headless references instead of a structural `look` shape alone.")

repl("- **M8a `printf",
     "- **plan M8a Libbet boots to its start screens in the terminal — the** retired (superseded by `libbet-title`): GOAL.md says \"The command is now `opengb` … `gb-cli` is not kept as a second name\", so the `cargo run -q -p gb-cli` play leg cannot run; `libbet-title` (`cargo test -q -p gb-core --test libbet_title`) is the unchanged title-screen assertion, and the terminal boot leg is now proved by `t1-ux` against the release `opengb` binary.")

repl("- **Libbet arrows `printf",
     "- **plan fix: [ux] arrows do not roll Libbet on the play floor — Up/R** retired (superseded by `t1-ux`): GOAL.md says \"The command is now `opengb` … `gb-cli` is not kept as a second name\", so the `gb-cli` release binary no longer exists, and the all-four-directions-in-1s demand is not a correct-build invariant — a seeded floor can wall a direction (NOTES.md [m8]: the floor layout is seeded `rand() ^ nmis`). `t1-ux` proves keys change the picture at all reporter sizes and `t4-ux` presses Right/x into the floor on a kitty-probe pty.")

path.write_text("".join(lines))
print("rewrote 12 retirement entries")
