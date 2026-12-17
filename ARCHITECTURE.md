# ARCHITECTURE.md — gb-cli (no code yet; planned layout for the first increment)

Modules and one job each (cargo workspace):
- `gb-core` (pure, no I/O, no unsafe) — `cartridge.rs`: .gb load → title, type name, ROM/RAM sizes, header checksum, MBC1 banking; `cpu.rs`: LR35902 registers + instruction execution; `mmu.rs`: address map + DMG IO registers (joypad $FF00, SB/SC serial, TIMA/TMA/TAC, IF/IE) + post-boot register state; `ppu.rs`: line renderer (LY/STAT/LYC, window, objects) → 4-shade framebuffer; `gb.rs`: the console — wires the modules, steps one frame.
- `gb-cli` — `main.rs`: flags (--info/--headless/--serial/--log/--frames/--screenshot), run loop, PNG write; `term.rs`: 160×73 size check, raw mode, half-block + status line drawing, key map (arrows/X/Z/Enter/Backspace).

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
    pub fn step(&mut self, cycles: u32);  // consume cycles: CPU + PPU + timer
    pub fn frame_buffer(&self) -> &[u8];  // 160*144, values 0–3
}
```

Dependencies: `gb-cli` → `gb-core` only; core never references CLI/terminal; inside core: `gb.rs` → {cartridge, cpu, mmu, ppu}.
Tests/checks/data: unit tests inline in core modules (header, checksum, PPU); `./verify.sh` = build+test+clippy+fmt; `roms/` (dmg-acid2.gb, libbet.gb + LICENSES.md) committed; Blargg ROMs + reference-dmg.png downloaded at test time into a git-ignored `test-roms/` (add to .gitignore); per-item acceptance checks via openloop look/firstdiff + gameboy-doctor.
