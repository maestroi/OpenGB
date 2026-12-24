# Dev Profile Speed

- **our build** (verified by timing runs, 2026-12-24): the workspace
  `Cargo.toml` sets `[profile.dev] opt-level = 2` (the per-package
  `[profile.dev.package.opengb] opt-level = 1` override still applies
  to the `opengb` crate itself). `verify.sh` is unchanged: its
  `cargo test --workspace` leg and the debug `CARGO_BIN_EXE_opengb`
  built for `tobu_dash`/`tobu_dashdiag` now run optimised `gb-core`.
  Measured: `tobu_dash` 93.53s and `tobu_dashdiag` 93.22s (unoptimised,
  from the recorded 560s-still-running run) → 11.02s and 10.97s;
  `./verify.sh` green in 2m27s. Same tests, same assertions, nothing
  excluded/skipped/split. Guarded by `checks/test_dev_profile.py`
  (red before, green after). Related: [[Acceptance Checks]]
