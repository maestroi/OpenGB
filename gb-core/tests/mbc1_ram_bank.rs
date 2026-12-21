//! MBC1 RAM banking gated by physical RAM size (Pan Docs "MBC1": the
//! secondary register at $4000–$5FFF supplies RAM-bank bits only on 32 KiB
//! RAM carts; on an 8 KiB RAM cart the upper bits are ignored, in either
//! mode). Mirrors Mooneye `emulator-only/mbc1/ram_64kb.gb`, whose header is
//! type $03, ROM code $01 (64 KiB), RAM code $02 (8 KiB): it selects
//! $4000=$FC..$FF and expects $A000–$BFFF data to survive in mode 1.

use gb_core::cartridge::Cartridge;
use gb_core::mmu::Mmu;

fn mbc1_cart(rom_code: u8, ram_code: u8) -> Cartridge {
    let size = match rom_code {
        0x01 => 64 * 1024,
        _ => panic!("test helper only builds ROM code $01"),
    };
    let mut b = vec![0u8; size];
    b[0x0134..0x0134 + "TESTCART".len()].copy_from_slice(b"TESTCART");
    b[0x0147] = 0x03; // MBC1+RAM+BATTERY
    b[0x0148] = rom_code;
    b[0x0149] = ram_code;
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    Cartridge::load(&b).expect("synthetic MBC1 cart loads")
}

#[test]
fn mbc1_8kb_ram_secondary_register_ignored_in_mode1() {
    // ram_64kb.gb header: 64 KiB ROM, 8 KiB RAM.
    let cart = mbc1_cart(0x01, 0x02);
    assert_eq!(cart.sizes(), (64 * 1024, 8 * 1024));
    let mut mmu = Mmu::new(&cart);
    mmu.write(0x0000, 0x0A); // RAM enable
    mmu.write(0x6000, 0x01); // banking mode 1
    mmu.write(0x4000, 0x03); // secondary register: bank 3 if it applied
    mmu.write(0xA000, 0x42);
    mmu.write(0x4000, 0x00);
    assert_eq!(
        mmu.read(0xA000),
        0x42,
        "8 KiB RAM has one bank: secondary register must not move $A000"
    );
}

#[test]
fn mbc1_32kb_ram_secondary_register_banks_in_mode1() {
    let cart = mbc1_cart(0x01, 0x03); // 32 KiB RAM: four 8 KiB banks
    let mut mmu = Mmu::new(&cart);
    mmu.write(0x0000, 0x0A);
    mmu.write(0x6000, 0x01);
    mmu.write(0x4000, 0x03);
    mmu.write(0xA000, 0x42);
    mmu.write(0x4000, 0x00);
    mmu.write(0xA000, 0x99);
    assert_eq!(mmu.read(0xA000), 0x99, "bank 0 holds its own byte");
    mmu.write(0x4000, 0x03);
    assert_eq!(mmu.read(0xA000), 0x42, "bank 3 holds its own byte");
}
