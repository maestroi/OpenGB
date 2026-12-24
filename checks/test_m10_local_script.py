"""Unit-lock for checks/m10_local.sh's own shape (m10-local bullet, CHECKS.md).

The DONE gate runs `ci-local` (`./checks/acceptance-m10.sh && ./verify.sh`),
which already proves workflows/version/README/CHANGELOG from a fresh clone,
so m10_local.sh must NOT re-run `./checks/acceptance-m10.sh` (that made the
gate build the fresh clone twice). It must keep every assertion of its own:
fresh-clone release `opengb` binary exists, the `openloop play` leg, the
key leg, the structural floor judge, and the `m10-local: ok` ending.
"""

import re
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("m10_local.sh").read_text()


def code_lines(text):
    return [ln for ln in text.splitlines() if not ln.lstrip().startswith("#")]


class M10LocalScript(unittest.TestCase):
    def test_no_acceptance_m10_rerun(self):
        for ln in code_lines(SCRIPT):
            self.assertNotIn("acceptance-m10.sh", ln,
                             "m10_local.sh must not re-run acceptance-m10.sh: "
                             "ci-local already covers it (DONE gate builds the "
                             "fresh clone twice otherwise)")

    def test_keeps_own_assertions(self):
        body = "\n".join(code_lines(SCRIPT))
        for needle in (
            "git clone",                       # fresh clone
            "target/release/opengb",          # release binary path
            "openloop play --size 160x80 --pace 0",
            "roms/libbet.gb",
            "m10_local.py",                   # structural floor judge
            "m10-local: ok",                  # ending
        ):
            self.assertIn(needle, body, f"m10-local lost assertion: {needle}")

    def test_key_leg_checks_all_four_arrows(self):
        self.assertRegex(SCRIPT, r"for c in r1 r2 r3 r4")
        self.assertRegex(SCRIPT, r"no roll moved the marble")

    def test_no_stale_leg1_header(self):
        # the acceptance-m10 re-run is gone from code AND comments (the new
        # header note names `acceptance-m10`/`ci-local` without the .sh call)
        self.assertNotIn("acceptance-m10.sh", SCRIPT)


if __name__ == "__main__":
    unittest.main()