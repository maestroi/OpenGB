# DIRECTION.md — gb-cli

**Focus:** Make the real program run end to end on a real ROM: the CLI is a stub that only prints "workspace skeleton (M1); no game yet". Wire `gb-cli/src/main.rs` to `gb-core`'s `gb.rs` (post-boot state → step → framebuffer → PNG). Proven by the top M3a item's check: `cargo run -q -p gb-cli -- --headless --frames 3 --screenshot /tmp/opencode/m3a.png roms/dmg-acid2.gb && test -s /tmp/opencode/m3a.png`.

**Parked:** CI outcomes/release pipeline ([devops], M9) — nothing to run in CI until the emulator works; Libbet play (M8) and Gameboy Doctor logs (M7) — behind CPU correctness (M5/M6); sound (non-goal).

**Watch:** Five increments went green (check tooling, M1) while the product still prints a stub line; check-script polish must not queue ahead of the wire-up — the next session adds no more test tooling, it wires the stack.

**Rulings:**
- Tags/releases/merges are a person's action, so no check may require one; the release is proved locally instead: the release workflow exists, parses and declares its tag trigger; a fresh clone builds; a local build with the manifest's version prints it (carried from PLAN.md's Shape ruling).
- MVP = M8 (Libbet plays in the terminal) per ACCEPTANCE's ladder; correctness rungs M5–M7 precede it, polish (M9/M10) follows; items follow ACCEPTANCE's milestone order.
- The Libbet gif cannot be a pixel reference — `openloop look` returned 0% even for a capture encoded from its own frame 579; m8.sh judges structurally with lookshape (160×144 frame + shape) instead.
- Blargg test ROMs state no licence: never committed; `checks/fetch-test-roms.sh` fetches them at test time with sha1 verification into git-ignored `test-roms/`.
- This run: the CLI is a stub, so the wire-up increment sits at the top of the unchecked items and the old M3a line merged into it (they verified the same command).
