# Changelog

All user-facing changes to gb-cli, newest first. The release workflow
(`.github/workflows/release.yml`) publishes the section under `## <version>`
as the GitHub Release notes, and the pushed tag `v<version>` must match the
version in the root `Cargo.toml`.

## 0.1.0

First rungs of the ladder (M1–M3a) — the workspace exists and the whole
stack is wired end to end, headless:

- Cargo workspace: `gb-core` (pure core — no I/O, no unsafe) and `gb-cli`.
- Cartridge header parsing: title (incl. the $0143 colour-flag case), type,
  ROM/RAM sizes and the $014D header checksum.
- End-to-end headless run: `gb-cli --headless --frames N --screenshot
  out.png ROM` boots from the post-boot DMG state, steps the CPU over the
  cartridge and saves the 160×144 framebuffer as a PNG. The picture is still
  blank — the PPU draws real tiles at M3b.
- Terminal play, `--info`, `--serial` and `--log` arrive with later
  milestones (M4, M2, M5, M7).
