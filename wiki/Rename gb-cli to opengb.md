# Rename gb-cli to opengb

- **verified** (GOAL.md, this goal): the command is now `opengb`; `gb-cli`
  is not kept as a second name. M1a renamed the workspace member/directory
  `gb-cli` → `opengb`, the package/binary, the library crate
  (`gb_cli::` → `opengb::`), and every user-facing string in `main.rs`
  (`--version` prints `opengb <manifest version>`, `--help` usage line,
  `die()` prefix, no-args hint, terminal-too-small messages).
- **our build**: `cargo test -q -p opengb --test opengb_name` (2 tests)
  asserts the above by locating the binary by walking up from the test
  executable, so it failed as an assertion — not a compile error — while
  the binary was still `gb-cli`. Related: [[Acceptance Checks]].
- **verified** (our build, M1a check): release `opengb --headless --frames 3
  --screenshot` on `roms/dmg-acid2.gb` yields a 160×144 PNG read back by
  Pillow; `./verify.sh` passes with the rename, including the
  `checks/*.py`/`checks/m*.sh` helpers updated from `-p gb-cli` /
  `target/*/gb-cli` to `opengb`. CI workflows and README still say
  `gb-cli` — that is the devops/docs items, not M1a.
