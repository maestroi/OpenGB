# ARCHITECTURE.md — opengb (layout; M3b state noted inline)

Modules and one job each (cargo workspace):
- `gb-core` (pure, no I/O, no unsafe) — `cartridge.rs`: .gb load → title, type name, ROM/RAM sizes, header checksum, MBC1 banking; `cpu.rs`: LR35902 registers + instruction execution (timer-register reads via LDH A,(a8)/LD A,(C) are deferred by gb.rs by one cycle); `mmu.rs`: address map + DMG IO registers (joypad $FF00, SB/SC serial, timer: DIV is the high byte of a 16-bit system counter, TIMA increments on the falling edge of the TAC-selected counter bit 9/3/5/7 while enabled, DIV/TAC changes can themselves tick TIMA, overflow reloads TMA and sets IF bit 2 one M-cycle later — a TIMA write in the overflow cycle cancels it, a TMA write in the reload window is the value copied — IF/IE, OAM $FE00) + cartridge mappers (MBC1/MBC3/MBC5: MBC3 = 7-bit ROM bank 0→1, RAM/Timer enable gating RTC $08–$0C, $00→$01 latch, clock never ticks) + post-boot register state; `ppu.rs`: **line renderer** — at each 456-cycle line boundary it renders the scanline that just ended (BG with SCY/SCX, window with WY/WX + own line counter, objects with 8×16/flips/priority), then advances LY and raises VBlank/STAT interrupts. Rendering at line *end* is required: dmg-acid2 rewrites LCDC/WX/SCX per line through LYC interrupts, so a line must be drawn with the state its own CPU phase left behind; `gb.rs`: the console — interleaves PPU and CPU one scanline at a time (`ppu.line_cycles()`) and services interrupts; DIV/TIMA tick **per executed instruction** inside the CPU loop (M6: instr_timing calibrates against a timer overflow ~32 cycles after a TIMA write, so an increment may not precede the CPU cycles that caused it — a per-chunk tick ran up to 455 cycles ahead). Interrupt service is "a regular call" per Pan Docs "Interrupts": the PC alone is pushed (flags are NOT saved) and the vector jumped to; RETI = RET + re-enable IME; a halted CPU wakes on IF&IE even with IME off (the halt bug) and resumes without an ISR; EI's effect is delayed one instruction. Accessors for tests/CLI: `cpu()`, `mmu()`, `mmu_mut()`, `frame_buffer()`.
- `opengb` — `main.rs`: flags (--info/--headless/--serial/--log/--frames/--screenshot/--help/--version), run loop, PNG write; `term.rs`: integer-scale layout (T2 + reopen: the picture draws at the largest whole-number scale that fits — s ∈ {1,2,4,8}, each dividing 160 and 72 evenly so every block is the same size — centred, 1:1 at ≥160×73; windows under 20×10 keep the clamped fractional fit), raw mode, half-block + status line drawing, key map (arrows/X/Z/Enter/Backspace); `graphics.rs` (T3): the real-pixel rungs — `detect()` is a cascade of each protocol's own documented probe on one tty (kitty APC query action `a=q` + DA1, then CSI 14t/16t; sixel = DA1 answered with level code 4; iTerm2 = `OSC 1337;Capabilities` Feature Reporting advertising FILE `F`) and returns a `Backend`; with `TMUX` set it returns `None` without probing (tmux's pane contents are text-only — capture-pane/scrollback cannot see the rungs, and tmux answers DA1 with a sixel level code — so inside tmux GOAL.md's half-block picture stays; the rungs remain for terminals that speak them directly); `apc_frame()` encodes the 160×144 framebuffer as f=24 RGB APC G chunks (3072-byte chunks → 4096-char base64) at whole-number scale, `sixel_frame()` as a DCS sixel image (24 bands × 160 columns, four shade registers, bit 0 = top row), `iterm_frame()` as a 160×144 RGB PNG behind `OSC 1337;File=`. Separate module so the protocol logic stays out of `term.rs`'s half-block path, which is the untouched fallback for every terminal answering no probe. (Boundary note: the sixel+iTerm ticket extended `detect()` from `Option<(u32,u32)>` to `Option<Backend>` in the same module — term.rs picks the play loop from it; the half-block path is unchanged.)

Interfaces (the only cross-crate surface):
```rust
pub struct Cartridge;
impl Cartridge {
    pub fn load(bytes: &[u8]) -> Result<Cartridge, CartridgeError>;
    pub fn title(&self) -> &str;  pub fn kind(&self) -> CartKind; // RomOnly|Mbc1|Mbc3|Mbc5
    pub fn type_name(&self) -> &'static str; // M2a/M3a: full $0147 name; MBC5 RAM/battery/rumble suffixes, MBC3 $0F/$13 MBC3+RAM+BATTERY and $10/$12 MBC3+RAM, bare kind name otherwise
    pub fn sizes(&self) -> (u32, u32);  pub fn checksum_ok(&self) -> bool;
}
pub struct CpuState; // A F B C D E H L SP PC + IME
pub trait Observer {  // implemented in opengb; drives --log and --serial
    fn before_exec(&mut self, s: &CpuState, pc_mem: [u8; 4]);  fn serial_byte(&mut self, b: u8);
}
pub struct Gb;
impl Gb {
    pub fn new(cart: Cartridge) -> Gb;  pub fn set_observer(&mut self, o: Box<dyn Observer>);
    pub fn set_log_mode(&mut self);  // M7a: LY ($FF44) reads $90 in log mode only
    pub fn step(&mut self, cycles: u32);  // consume cycles: CPU + PPU + timer
    pub fn frame_buffer(&self) -> &[u8];  // 160*144, values 0–3
}
```

Dependencies: `opengb` → `gb-core` only; core never references CLI/terminal; inside core: `gb.rs` → {cartridge, cpu, mmu, ppu}.
Tests/checks/data: unit tests inline in core modules (header, checksum, PPU); `./verify.sh` = build+test+clippy+fmt; `roms/` (dmg-acid2.gb, libbet.gb + LICENSES.md) committed; Blargg ROMs + reference-dmg.png downloaded at test time into a git-ignored `test-roms/` (add to .gitignore); per-item acceptance checks via openloop look/firstdiff + gameboy-doctor.
