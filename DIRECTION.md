# DIRECTION.md — gb-cli

**Focus:** M3b — the PPU draws acid2's real picture (tiles and the four shades, not the blank stub frame), proven by `cargo run -q -p gb-cli -- --headless --frames 60 --screenshot /tmp/opencode/m3b.png roms/dmg-acid2.gb && ! python3 checks/png.py /tmp/opencode/m3b.png | grep -q "^blank"`; then M3 pixel-matches reference-dmg.png.

**Parked:** CI outcome runs/release.yml (M9/[devops]) until the emulator works; Libbet play (M8) and Gameboy Doctor logs (M7) behind CPU correctness (M5/M6); sound (non-goal); no new check tooling — the gates are built and tested.

**Watch:** Every green so far was tooling/unit work; the first product-truth check (m3.sh vs reference-dmg.png) is still red on the PPU stub, and CPU cycle counts are best-effort until M6 pins them — attack those, add no polish.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run: the CLI is a stub, so the wire-up increment sits at the top of the unchecked items and the old M3a line merged into it (they verified the same command).
- This run (lead): the loop had never run the [checks]/M1/M3a item checks; each was run once and passes rc0, so the stack is wired end to end (blank frame is M3b's job): no wiring increment, no PLAN edit, and evidence files already follow `<check>.png / <check>.ref.png / <check>.txt`.
