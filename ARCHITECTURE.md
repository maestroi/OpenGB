# ARCHITECTURE.md — gb-cli (layout; M3b state noted inline)

Modules and one job each (cargo workspace):
- `gb-core` (pure, no I/O, no unsafe) — `cartridge.rs`: .gb load → title, type name, ROM/RAM sizes, header checksum, MBC1 banking; `cpu.rs`: LR35902 registers + instruction execution; `mmu.rs`: address map + DMG IO registers (joypad $FF00, SB/SC serial, TIMA/TMA/TAC — overflow sets IF bit 2 and reloads TMA, IF/IE, OAM $FE00) + post-boot register state; `ppu.rs`: **line renderer** — at each 456-cycle line boundary it renders the scanline that just ended (BG with SCY/SCX, window with WY/WX + own line counter, objects with 8×16/flips/priority), then advances LY and raises VBlank/STAT interrupts. Rendering at line *end* is required: dmg-acid2 rewrites LCDC/WX/SCX per line through LYC interrupts, so a line must be drawn with the state its own CPU phase left behind; `gb.rs`: the console — interleaves PPU and CPU one scanline at a time (`ppu.line_cycles()`) and services interrupts; DIV/TIMA tick **per executed instruction** inside the CPU loop (M6: instr_timing calibrates against a timer overflow ~32 cycles after a TIMA write, so an increment may not precede the CPU cycles that caused it — a per-chunk tick ran up to 455 cycles ahead). Interrupt service is "a regular call" per Pan Docs "Interrupts": the PC alone is pushed (flags are NOT saved) and the vector jumped to; RETI = RET + re-enable IME; a halted CPU wakes on IF&IE even with IME off (the halt bug) and resumes without an ISR; EI's effect is delayed one instruction. Accessors for tests/CLI: `cpu()`, `mmu()`, `mmu_mut()`, `frame_buffer()`.
- `gb-cli` — `main.rs`: flags (--info/--headless/--serial/--log/--frames/--screenshot/--help/--version), run loop, PNG write; `term.rs`: scale-to-fit layout (T2: the picture scales to the terminal window keeping the Game Boy's shape, 1:1 at ≥160×73), raw mode, half-block + status line drawing, key map (arrows/X/Z/Enter/Backspace); `graphics.rs` (T3): kitty graphics protocol — `detect()` sends the documented probe (APC query action `a=q` then DA1) and CSI 14t/16t, `apc_frame()` encodes the 160×144 framebuffer as f=24 RGB APC G chunks (3072-byte chunks → 4096-char base64) at whole-number scale. Separate module so the protocol logic stays out of `term.rs`'s half-block path, which is untouched fallback for every non-kitty terminal.

Interfaces (the only cross-crate surface):
```rust
pub struct Cartridge;
impl Cartridge {
    pub fn load(bytes: &[u8]) -> Result<Cartridge, CartridgeError>;
    pub fn title(&self) -> &str;  pub fn kind(&self) -> CartKind; // RomOnly|Mbc1|Mbc3|Mbc5
    pub fn sizes(&self) -> (u32, u32);  pub fn checksum_ok(&self) -> bool;
}
pub struct CpuState; // A F B C D E H L SP PC + IME
pub trait Observer {  // implemented in gb-cli; drives --log and --serial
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

Dependencies: `gb-cli` → `gb-core` only; core never references CLI/terminal; inside core: `gb.rs` → {cartridge, cpu, mmu, ppu}.
Tests/checks/data: unit tests inline in core modules (header, checksum, PPU); `./verify.sh` = build+test+clippy+fmt; `roms/` (dmg-acid2.gb, libbet.gb + LICENSES.md) committed; Blargg ROMs + reference-dmg.png downloaded at test time into a git-ignored `test-roms/` (add to .gitignore); per-item acceptance checks via openloop look/firstdiff + gameboy-doctor.
