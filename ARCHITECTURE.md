# ARCHITECTURE.md — opengb

Modules and one job each (cargo workspace; no unsafe, no emulation
crates, `gb-core` does no I/O):

- `gb-core` (pure) — `cartridge.rs`: .gb load → title, type name,
  ROM/RAM sizes, header checksum, error kinds `TooSmall` /
  `Unsupported(u8)`. Supported `$0147` kinds: `ROM ONLY` ($00), `MBC1`
  ($01–$03), `MBC3` ($0F–$13), `MBC5` ($19–$1E); `type_name()` gives
  the full Pan Docs name per code (e.g. `MBC3+RAM+BATTERY`,
  `MBC5+RUMBLE+RAM+BATTERY`); `has_battery()` is exactly the codes
  whose name ends in `+BATTERY` ($03, $0F, $13, $1B, $1E); ROM/RAM
  sizes come from `$0148`/`$0149` (RAM $02 = 8 KiB, $03 = 32 KiB,
  $04 = 128 KiB, $05 = 64 KiB). `cpu.rs` (with `cpu/alu.rs` and
  `cpu/shifts.rs`): LR35902 registers + instruction execution.
  Data accesses to timer registers $FF04–$FF07 are deferred by
  `gb.rs` to their M-cycle — read/write-only instructions access on
  the last cycle, read-modify-writes read next-to-last and write last,
  per Blargg's `mem_timing` — other accesses happen inside
  `exec_one`; `take_pending` / `queue_pending` / `complete_pending`
  carry the deferred access between the two. `mmu.rs`: address map +
  DMG IO registers (joypad $FF00, SB/SC serial, timer: DIV is the
  high byte of a 16-bit system counter, TIMA increments on the falling
  edge of the TAC-selected counter bit 9/3/5/7 while enabled,
  DIV/TAC changes can themselves tick TIMA, on overflow TIMA reads
  $00, IF bit 2 is requested 4 ticks after the overflow tick and TMA
  is copied on the 5th tick — a TIMA write in the overflow cycle
  cancels it, a TMA write in the reload window is the value copied —
  IF reads with upper bits $E0, raw in log mode; IE reads raw; OAM
  $FE00, OAM DMA: timed one byte per M-cycle over 160, CPU reaches
  only HRAM + $FF46 during it, source $FE00–$FFFF decodes as the WRAM
  mirror, OAM/VRAM access blocked in PPU modes 2/3) + cartridge
  mappers (MBC1: 5-bit ROM bank, secondary register, banking mode,
  RAM gate; MBC3: 7-bit ROM bank 0→1, RAM bank $00–$07 or clock
  register $08–$0C, $00→$01 latch, clock registers hold what was
  written and never tick; MBC5: 9-bit ROM bank in two parts, bank 0
  selectable at $4000–$7FFF, RAM bank $00–$0F, RAM gate) + serial
  timing: a SC write with bit 7 set starts a transfer without
  immediately clearing SC bit 7, raising IF bit 3 or emitting
  `serial_out`; an internal-clock transfer (SC bit 0 = 1) completes
  after 4096 cycles, an external-clock transfer never auto-completes,
  clearing SC bit 7 or re-arming SC cancels any pending completion
  + post-boot register state (PC=$0100, IME off). `ppu.rs`: line
  renderer — at each 456-cycle line boundary it renders the scanline
  that just ended (BG with SCY/SCX, window with WY/WX + own line
  counter, objects with 8×16/flips/priority), then advances LY and
  raises VBlank/STAT interrupts. Rendering at line *end* is required:
  dmg-acid2 rewrites LCDC/WX/SCX per line through LYC interrupts, so a
  line must be drawn with the state its own CPU phase left behind;
  `cycles_until_mode_change` / `sync_mode` expose mode 2/3 boundaries
  (80/252 cycles) and the current STAT mode to the MMU. `state.rs`: the
  save-state payload (goal 3) — little-endian `Writer`/`Reader` byte
  helpers plus `write_state`/`read_state` on `CpuState`, `Mmu` and `Ppu`
  (every field that decides what happens next: registers, memories, IO,
  timer counter state, serial, mapper registers and cartridge RAM, DMA
  and PPU progress); a state of another game (cartridge title), a
  cut-off file or an unknown tag is one `Err` line, never a panic.
  `gb.rs`: the console — interleaves PPU and CPU **per CPU step**
  (exec → timer tick, with deferred accesses completed at their
  M-cycle → PPU advance by the same cycles, so CPU/PPU stay
  phase-locked) and services interrupts; DIV/TIMA tick per executed
  instruction. Interrupt service is "a regular call" per Pan Docs:
  the PC alone is pushed (flags are NOT saved) and the vector jumped
  to, but dispatch is not atomic — IE/IF are re-checked after the
  high-byte push and a cancelled dispatch goes to the old SP with no
  IF ack (Mooneye `ie_push`); RETI = RET + re-enable IME; a halted
  CPU wakes on IF&IE even with IME off (the halt bug) and resumes
  without an ISR; EI's effect is delayed one instruction (a second EI
  while one is pending does not restart the delay), DI cancels a
  pending EI. Accessors: `cpu()`, `mmu()`, `mmu_mut()`,
  `frame_buffer()`, `cart_ram()` / `load_cart_ram()`,
  `take_serial()`, `debug_state()`.
- `opengb` — `battery.rs`: the only `.sav` I/O — `load()` gives the
  save target beside the ROM (`<ROM>.sav`, `+BATTERY` types only,
  header-$0149 size; missing = fresh, wrong-size = one stderr warning
  + fresh) and `save()` writes the raw `Gb::cart_ram()` image byte
  for byte. `main.rs`: flags (--info/--headless/--serial/--log/--frames/--screenshot/--input/--dump-state/--save-state/--load-state/--help/--version),
  run loop, PNG write, battery load at start and save at end of
  `--headless`; the state file is `OGBS` magic + format version (2) +
  u32 payload length + u32 FNV-1a checksum + `Gb::save_state` payload,
  written atomically (temp + rename), and `--load-state` restores
  headless and terminal alike. `statefile.rs`: that OGBS file I/O —
  magic, version, length and checksum validation (M3: each bad input —
  another game, cut off, changed bytes, foreign version — is one line
  saying what is wrong), atomic write and `state_path()`
  (`<ROM name>.state` beside the ROM) — as its own module shared by
  `main.rs` (`--save-state`/`--load-state`) and
  `term.rs`'s live F5/F9 (goal 3 M2), because both the CLI and the
  terminal key loop must read and write the same format.
  `term.rs`: integer-scale layout (the picture draws at
  the largest whole-number scale in `s ∈ {1,2,4,8}`, each dividing 160
  and 72 evenly so every block is the same size — centred, 1:1 at
  ≥160×73; windows under 20×10 keep the clamped fractional fit),
  raw mode, half-block + status line drawing, key map (arrows/X/Z/
  Enter/Backspace, `p` pauses/resumes — the play loop then skips
  `Gb::step` so the framebuffer is held, game keys are ignored, and
  every draw path that shows a status line gets a `paused` flag so it
  says `PAUSED` while paused; the status line lists every key
  including `p: pause`, `F5: save` and `F9: load`; F5/F9 (goal 3 M2)
  save and restore `statefile::state_path()` live, the status line
  confirming `STATE SAVED` / `STATE LOADED` / `NO STATE` for ~2 s); the
  play loop installs a
  `battery::LoadedSave` at start and writes `Gb::cart_ram()` back on
  quit, and paces at 59.73 fps with `catch_up_frames` (steps every
  elapsed frame interval, draws only the latest frame — drawn frames
  are dropped, game time never drifts). `graphics.rs`: the real-pixel
  rungs — `detect()` is a cascade of each protocol's own documented
  probe on one tty (kitty APC query action `a=q` + DA1, then sixel =
  DA1 answered with level code 4, then iTerm2 = `OSC
  1337;Capabilities` Feature Reporting advertising FILE `F`) and
  returns a `Backend`; with `TMUX` set it returns `None` without
  probing (tmux's pane contents are text-only). `apc_frame()` encodes
  the 160×144 framebuffer as f=24 RGB APC G chunks (3072-byte chunks
  → 4096-char base64) at whole-number scale, `sixel_frame()` as a DCS
  sixel image (24 bands × 160 columns, four shade registers, bit 0 =
  top row), `iterm_frame()` as a 160×144 RGB PNG behind
  `OSC 1337;File=`. Separate module so the protocol logic stays out
  of `term.rs`'s half-block path, which is the fallback for every
  terminal answering no probe. (The iTerm2 loop draws the picture
  only — it has no status line; the kitty loop shows the status line
  only when it fits under the picture.)

Interfaces (the only cross-crate surface):
```rust
pub struct Cartridge;
impl Cartridge {
    pub fn load(bytes: &[u8]) -> Result<Cartridge, CartridgeError>;
    pub fn title(&self) -> &str;  pub fn kind(&self) -> CartKind; // RomOnly|Mbc1|Mbc3|Mbc5
    pub fn type_name(&self) -> &'static str; // full $0147 name, e.g. MBC3+RAM+BATTERY, MBC5+RAM+BATTERY
    pub fn has_battery(&self) -> bool; // $0147 codes ending +BATTERY ($03/$0F/$13/$1B/$1E)
    pub fn bytes(&self) -> &[u8];  pub fn sizes(&self) -> (u32, u32);  pub fn checksum_ok(&self) -> bool;
}
pub struct CpuState; // A F B C D E H L SP PC + IME, halted, ei_delay
pub trait Observer {  // implemented in opengb; drives --log and --serial
    fn before_exec(&mut self, s: &CpuState, pc_mem: [u8; 4]);  fn serial_byte(&mut self, b: u8);
}
pub struct Gb;
impl Gb {
    pub fn new(cart: &Cartridge) -> Gb;  pub fn set_observer(&mut self, o: Box<dyn Observer>);
    pub fn set_log_mode(&mut self);  // LY ($FF44) reads $90 in log mode only
    pub fn step(&mut self, cycles: u32);  // consume cycles: CPU + PPU + timer
    pub fn load_cart_ram(&mut self, data: &[u8]) -> bool; // exact $0149 size only, else RAM untouched
    pub fn cart_ram(&self) -> &[u8];  // raw RAM image for the .sav file
    pub fn take_serial(&mut self) -> Vec<u8>;
    pub fn debug_state(&self) -> crate::mmu::DebugState;  // pc/halted/ime, LCDC/LY/STAT, VRAM/OAM non-zero counts, rom_bank/rom_bank_hi/mode1; render() is key=value lines
    pub fn save_state(&self) -> Vec<u8>;  // goal 3: the whole machine moment as payload bytes
    pub fn load_state(&mut self, bytes: &[u8]) -> Result<(), String>;  // one-line Err on another game / cut-off / unknown tag; a refused load re-applies the pre-load moment (never half-loaded, M3)
    pub fn frame_buffer(&self) -> &[u8];  // 160*144, values 0–3
}
```

Dependencies: `opengb` → `gb-core` only; core never references
CLI/terminal; inside core: `gb.rs` → {cartridge, cpu, mmu, ppu}.
Tests/checks/data: unit and integration tests inline / in
`gb-core/tests/` and `opengb/tests/`; `./verify.sh` = build+test+
clippy+fmt; `roms/` (dmg-acid2.gb, libbet.gb, tobu.gb + LICENSES.md)
committed; Blargg ROMs, Mooneye zip, Renegade Rush and
reference-dmg.png downloaded at test time into a git-ignored
`test-roms/` from the URLs in `REFERENCES.md` (`.sav` files likewise
never committed); per-milestone acceptance checks in
`checks/acceptance-m1.sh` … `checks/acceptance-m10.sh`.
