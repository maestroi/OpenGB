#!/usr/bin/env python3
"""test_t5_ux.py — guarding test for the restored checks/t5_ux.py.

The script was orphaned by notes-only resets (wiki: Loop Resets and
Orphaned Checks). It must stay in-tree, byte-identical to orphan commit
01aa7ec except for the GOAL.md rename gb-cli -> opengb in its
binary-selection defaults, and it must run green. Run:
python3 -m unittest checks.test_t5_ux (or python3 checks/test_t5_ux.py)."""
import hashlib
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "checks" / "t5_ux.py"
# sha256 of `git show 01aa7ec:checks/t5_ux.py` (pre-rename form).
ORPHAN_SHA256 = (
    "677617d9f8bffdece91c0ecaf13ab95ccead06b4d42a9107e95d81fb532ac4c7"
)


class TestT5UxRestored(unittest.TestCase):
    def test_exists_and_matches_orphan_except_rename(self):
        self.assertTrue(SCRIPT.is_file(), "checks/t5_ux.py is absent")
        data = SCRIPT.read_bytes()
        self.assertNotIn(b"gb-cli", data)
        # Undo the rename: the only permitted difference from the orphan.
        self.assertEqual(
            hashlib.sha256(data.replace(b"opengb", b"gb-cli")).hexdigest(),
            ORPHAN_SHA256,
        )

    def test_runs_green(self):
        self.assertTrue(SCRIPT.is_file(), "checks/t5_ux.py is absent")
        result = subprocess.run(
            [sys.executable, str(SCRIPT)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=300,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("t5-ux: ok", result.stdout)


if __name__ == "__main__":
    unittest.main()
