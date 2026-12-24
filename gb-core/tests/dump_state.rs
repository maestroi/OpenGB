//! M7b-2a headless state-dump probe: `Mmu::debug_state` (via `Gb::debug_state`)
//! reports the diagnosis fields — CPU pc/halted/ime, LCDC/LY/STAT, VRAM/OAM
//! occupancy, MBC1 rom_bank/rom_bank_hi/mode1 — without changing behaviour.
//! Ground truth is the state the test itself sets through the public
//! accessors/writes, plus the post-boot DMG state in `Gb::new`.

use gb_core::cartridge::Cartridge;
use gb_core::cpu::CpuState;
use gb_core::gb::Gb;
use gb_core::mmu::Mmu;

fn mbc1_cart() -> Cartridge {
    let mut b = vec![0u8; 64 * 1024];
    b[0x0134..0x0134 + "TESTCART".len()].copy_from_slice(b"TESTCART");
    b[0x0147] = 0x03; // MBC1+RAM+BATTERY
    b[0x0148] = 0x01; // 64 KiB ROM
    b[0x0149] = 0x02; // 8 KiB RAM
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    Cartridge::load(&b).expect("synthetic MBC1 cart loads")
}

#[test]
fn debug_state_reports_cpu_lcd_memory_and_mbc1_state() {
    let cart = mbc1_cart();
    let mut mmu = Mmu::new(&cart);
    // Mapper: rom_bank 5, upper bits 2, mode 1.
    mmu.write(0x2000, 0x05);
    mmu.write(0x4000, 0x02);
    mmu.write(0x6000, 0x01);
    // LCD registers as the PPU would leave them (io_set, like Ppu::sync).
    mmu.io_set(0x40, 0x99); // LCDC
    mmu.io_set(0x44, 0x2A); // LY
    mmu.io_set(0x41, 0xA3); // STAT
                            // Two non-zero VRAM bytes, one non-zero OAM byte (mode 0: writes land).
    mmu.write(0x8000, 0xAB);
    mmu.write(0x9001, 0x01);
    mmu.write(0xFE00, 0x80);
    let mut cpu = CpuState::new();
    cpu.pc = 0x0150;
    cpu.halted = true;
    cpu.ime = true;

    let s = mmu.debug_state(&cpu);
    assert_eq!(s.pc, 0x0150);
    assert!(s.halted);
    assert!(s.ime);
    assert_eq!(s.lcdc, 0x99);
    assert_eq!(s.ly, 0x2A);
    assert_eq!(s.stat, 0xA3);
    assert_eq!(s.vram_nonzero, 2);
    assert_eq!(s.oam_nonzero, 1);
    assert_eq!(s.rom_bank, 5);
    assert_eq!(s.rom_bank_hi, 2);
    assert!(s.mode1);
    assert_eq!(
        s.render(),
        "pc=0150\nhalted=true\nime=true\nlcdc=99\nly=2A\nstat=A3\n\
         vram_nonzero=2\noam_nonzero=1\nrom_bank=0005\nrom_bank_hi=02\nmode1=true\n"
    );
}

#[test]
fn gb_debug_state_at_power_on() {
    let cart = mbc1_cart();
    let gb = Gb::new(&cart);
    let s = gb.debug_state();
    assert_eq!(s.pc, 0x0100, "post-boot PC (GOAL Power Up Sequence)");
    assert!(!s.halted);
    assert!(!s.ime);
    assert_eq!(s.lcdc, 0x91, "post-boot LCDC");
    assert_eq!(s.ly, 0);
    assert_eq!(s.stat, 0x85, "post-boot STAT");
    assert_eq!(s.vram_nonzero, 0);
    assert_eq!(s.oam_nonzero, 0);
    assert_eq!(s.rom_bank, 1, "power-on bank 1 at $4000-$7FFF");
    assert_eq!(s.rom_bank_hi, 0);
    assert!(!s.mode1);
}
