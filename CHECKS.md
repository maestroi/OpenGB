# CHECKS.md — ground-truth checks that run today (exit 0 = pass)

Checks for the milestone scripts (`checks/m1.sh … m9.sh`) are not listed here:
each proves its ACCEPTANCE milestone and only passes once that milestone's code
exists (see PLAN.md). The two below run today and can fail:

- **test-roms**: `./checks/fetch-test-roms.sh --check`
  (sha1-verifies the 14 downloaded ROMs/references against REFERENCES.md and the
  recorded hashes; fails on a missing file or mismatch — seen red on a corrupted
  `instr_timing.gb`)
- **png-helper**: `python3 checks/test_png.py`
  (checks/png.py read back with exact expected values from Pillow-built images;
  seen red against a stub that printed "blank" for everything)
- **check-gates**: `python3 checks/test_lookgate.py && python3 checks/test_lookshape.py`
  (the gates m4.sh/m8.sh judge terminal captures with, against real `openloop
  look` output lines; seen red against stubs that exit 0 for everything — the
  one-pixel-off and blank-capture cases fail for real)
