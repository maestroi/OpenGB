# NOTES.md

- [checks] dmg-acid2's README states no frame count N (PLAN assumed one) — m3.sh uses
  --frames 600 (~10 s, picture is static once drawn); tune in M3 if needed. ROM result
  strings are ground truth via `strings`: cpu_instrs ends "Passed all tests", the
  individuals and instr_timing end "Passed"; gameboy-doctor is pure Python (clone only,
  truth logs in-repo, `gameboy-doctor LOG cpu_instrs N`), and the 11 individual ROM
  filenames contain spaces/commas — fetch-test-roms.sh holds their percent-encoded URLs.
- Evidence (all run 2026-12-17): `./checks/fetch-test-roms.sh --check` →
  "test-roms: all 14 files present and sha1-verified" (rc 0); corrupted
  instr_timing.gb → "SHA1 MISMATCH instr_timing/instr_timing.gb (want f740e20f…, got
  d596aa40…)" rc 1, re-fetch restored rc 0; `python3 checks/test_png.py` → "Ran 7 tests
  … OK" (seen red: 6 failures against a stub printing "blank" for everything);
  `./checks/m1.sh` → "m1: no Cargo.toml" rc 1 (correct — M1 not met yet); increment
  check → "checks-ready"; `./verify.sh` → "verify.sh: no Cargo.toml yet — nothing to
  check." (green).
- CI for outcomes 1–3/5 is deferred to the [devops] item (PLAN puts the pipeline there;
  m9.sh already asserts ci.yml runs it); no .github/workflows yet, so none added here.
- [qa] reopened "[checks] Build one check script per ACCEPTANCE.md milestone — `checks/m1.sh … checks/m9.sh`": GOAL NOT MET (m4/m8): m4.sh saves $EVID/m4.png but never compares or judges it — no `png.py cmp` vs test-roms/reference-dmg.png, no `look`; a gb-cli drawing garbage/blank behind a "DMG-ACID2" status line and exiting cleanly passes, so m4 exits 0 when M4 ("screen step vs reference", half-block picture) is not met; m8.sh likewise saves m8.png unjudged. Prove it by adding `python3 checks/png.py cmp "$EVID/m4.png" test-roms/reference-dmg.png` (or `openloop look $EVID/m4.png --ref test-roms/reference-dmg.png`) to m4.sh. | GOAL NOT MET (m9): m9.sh builds the fresh clone into /tmp/opencode/fresh/target but then checks `target/debug/gb-cli` (local path) — in a clean checkout where M9 is met it exits 1 (false negative, violates "exactly when met"); NOTES' "m9.sh already asserts ci.yml runs it [outcomes 1–3/5]" is false — it only greps fetch-test-roms/clippy/fmt, never the outcome runs GOAL "Done means" requires in CI. | ALSO: fetch-test-roms.sh header says dmg-acid2/libbet are "committed under roms/" — no roms/ exists (git ls-files has none), yet m2/m3/m8/m9 read roms/dmg-acid2.gb and roms/libbet.gb and nothing in the increment fetches them.
