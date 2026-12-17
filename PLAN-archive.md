# Plan archive (finished increments moved out of PLAN.md)

## Items

- [x] [checks] Build one check script per ACCEPTANCE.md milestone — `checks/m1.sh … checks/m9.sh`
  plus a sha1-verified downloader `checks/fetch-test-roms.sh` (into git-ignored `test-roms/`, added
  to .gitignore) and a small PNG helper `checks/png.py`; each `mN.sh` runs its milestone's
  acceptance check and exits 0 exactly when that milestone is met; nothing tests PLAN.md or the
  loop's own files (check: for f in checks/m?.sh; do test -x "$f" || exit 1; done && test
  "$(ls checks/m?.sh | wc -l)" = 9 && echo checks-ready)
- [x] M1 Workspace builds clean: cargo workspace with `gb-core` (pure, no I/O, no unsafe) and
  `gb-cli` exists and builds; the verify.sh gate passes (check: ./checks/m1.sh)
- [x] M3a Wire the whole stack end to end (the CLI is a stub today — it only prints
  "workspace skeleton"): `gb-cli/src/main.rs` parses `--headless`/`--frames`/`--screenshot`
  and drives `gb-core`'s `gb.rs` (`new`/`step`/`frame_buffer`) over `cpu.rs`/`mmu.rs`/`ppu.rs`
  from the post-boot state (PC=$0100), saving the 160×144 framebuffer as a PNG (the picture
  may still be blank) (check: cargo run -q -p gb-cli -- --headless --frames 3 --screenshot
  /tmp/opencode/m3a.png roms/dmg-acid2.gb && test -s /tmp/opencode/m3a.png)
