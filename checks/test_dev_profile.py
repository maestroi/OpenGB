#!/usr/bin/env python3
"""Guard: debug workspace builds must be optimised (opt-level = 2).

The debug `cargo test --workspace` leg in verify.sh builds the
`CARGO_BIN_EXE_opengb` binary used by tobu_dash / tobu_dashdiag; with
no [profile.dev] opt-level the emulation loop runs unoptimised and
the leg runs past the loop's 10m0s limit. The general dev profile
must set opt-level = 2 (the per-package opengb opt-level = 1 override
may remain; gb-core is what the headless loop spends its time in).
"""
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class TestDevProfile(unittest.TestCase):
    def test_profile_dev_opt_level_2(self):
        text = (ROOT / "Cargo.toml").read_text()
        # A bare [profile.dev] section (not [profile.dev.package.*]).
        self.assertRegex(text, r"(?m)^\[profile\.dev\]\s*$")
        section = re.search(
            r"(?ms)^\[profile\.dev\]\s*\n(.*?)(?=^\[|\Z)", text
        )
        self.assertIsNotNone(section, "no [profile.dev] section found")
        self.assertRegex(section.group(1), r"(?m)^opt-level = 2\s*$")


if __name__ == "__main__":
    unittest.main()
