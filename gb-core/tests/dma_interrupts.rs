//! DMA / interrupt timing (Mooneye acceptance/oam_dma + interrupts):
//! EI's effect is delayed one instruction and DI cancels a pending EI
//! (Pan Docs "Interrupts"), IF/IE upper bits read as 1, interrupt dispatch
//! re-checks IE after the high-byte push and aborts to the old SP when the
//! request is cancelled by that push (Mooneye interrupts/ie_push), and OAM
//! DMA copies one byte per M-cycle over 160 M-cycles while the CPU can
//! reach only HRAM (Pan Docs "OAM DMA Transfer").

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;
use gb_core::mmu::Mmu;

fn cart_with(code: &[(u16, &[u8])]) -> Cartridge {
    let mut b = vec![0u8; 32 * 1024];
    b[0x0134..0x0134 + "DMATEST".len()].copy_from_slice(b"DMATEST");
    b[0x0147] = 0x00; // ROM ONLY
    b[0x0148] = 0x00; // 32 KiB
    for &(addr, bytes) in code {
        b[addr as usize..addr as usize + bytes.len()].copy_from_slice(bytes);
    }
    let mut x = 0u8;
    for &c in &b[0x0134..0x014D] {
        x = x.wrapping_sub(c).wrapping_sub(1);
    }
    b[0x014D] = x;
    Cartridge::load(&b).expect("synthetic ROM-only cart loads")
}

fn gb(code: &[(u16, &[u8])]) -> Gb {
    Gb::new(&cart_with(code))
}

#[test]
fn if_and_ie_upper_bits_read_as_one() {
    let mut m = Mmu::new(&cart_with(&[]));
    m.write(0xFF0F, 0x08);
    assert_eq!(
        m.read(0xFF0F),
        0xE8,
        "IF reads back written bit with $E0 set"
    );
    m.write(0xFF0F, 0x00);
    assert_eq!(m.read(0xFF0F), 0xE0, "IF reads $E0 when written $00");
    // IE reads raw (no $E0 mask: pushpop_af writes $B6, reads $B6).
    m.write(0xFFFF, 0xB6);
    assert_eq!(m.read(0xFFFF), 0xB6, "IE reads back what was written");
}

/// EI is delayed one instruction: with IF/IE already pending, the
/// instruction after EI runs before the handler is entered.
#[test]
fn ei_delay_lets_next_instruction_run_before_interrupt() {
    let mut g = gb(&[
        (
            0x0100,
            &[
                0xF3, // di
                0x3E, 0x04, // ld a, $04
                0xEA, 0xFF, 0xFF, // ld ($FFFF), a  ; IE = timer
                0xE0, 0x0F, // ldh ($0F), a       ; IF = timer
                0xFB, // ei
                0x06, 0x01, // ld b, $01 (must run first)
                0x00, // nop (handler must run before this, overwriting B)
                0x18, 0xFE, // jr -2 (spin, no B write after)
            ],
        ),
        (0x0050, &[0x06, 0x99, 0xD9]), // handler: ld b, $99; reti
    ]);
    g.step(400);
    assert_eq!(
        g.cpu().b,
        0x99,
        "handler ran after ld b,$01, not between EI and it"
    );
}

/// DI cancels a pending EI: EI followed immediately by DI enables nothing.
#[test]
fn di_cancels_pending_ei() {
    let mut g = gb(&[
        (
            0x0100,
            &[
                0xF3, // di
                0x3E, 0x04, // ld a, $04
                0xEA, 0xFF, 0xFF, // ld ($FFFF), a  ; IE = timer
                0xE0, 0x0F, // ldh ($0F), a       ; IF = timer
                0x06, 0x01, // ld b, $01 (set before EI/DI; handler would overwrite)
                0xFB, // ei
                0xF3, // di
                0x18, 0xFE, // jr -2 (spin, no B write after)
            ],
        ),
        (0x0050, &[0x06, 0x99, 0xD9]), // handler: ld b, $99; reti
    ]);
    g.step(400);
    assert_eq!(g.cpu().b, 0x01, "DI cancelled the pending EI");
}

/// ie_push round 1: with SP=$0000 the high-byte push writes $02 to $FFFF
/// (IE), clearing the timer request; dispatch aborts, PC goes to the old
/// SP ($0000, `jp hl`), IF is left untouched and IME stays off.
#[test]
fn interrupt_dispatch_cancelled_by_ie_push_goes_to_old_sp() {
    let mut g = gb(&[
        (0x0000, &[0xE9]), // jp hl
        (
            0x0100,
            &[
                0x21, 0x00, 0x02, // ld hl, finish
                0x3E, 0x04, // ld a, $04
                0xEA, 0xFF, 0xFF, // ld ($FFFF), a  ; IE = timer
                0xE0, 0x0F, // ldh ($0F), a       ; IF = timer
                0xFB, // ei
                0x00, // nop
                0x31, 0x00, 0x00, // ld sp, $0000
                0x3E, 0x04, // ld a, $04
                0xE0, 0x0F, // ldh ($0F), a       ; trigger
                0xC3, 0x08, 0x02, // jp fail
            ],
        ),
        (0x0200, &[0x06, 0x03, 0x18, 0xFE]), // finish: ld b, $03; jr -2
        (0x0208, &[0x06, 0x42, 0x18, 0xFE]), // fail: ld b, $42; jr -2
        (0x0050, &[0x06, 0x99, 0xD9]),       // handler: ld b, $99; reti
    ]);
    g.step(400);
    assert_eq!(
        g.cpu().b,
        0x03,
        "cancelled dispatch reached finish via $0000"
    );
    assert_eq!(g.mmu().io_get(0x0F) & 0x1F, 0x04, "IF untouched on cancel");
}

/// OAM DMA copies one byte per M-cycle (4 cycles): nothing lands before
/// the first M-cycle, and the last byte only after 160 M-cycles. While
/// active the CPU can reach only HRAM ($FF80-$FFFE).
#[test]
fn dma_copies_one_byte_per_m_cycle_and_blocks_non_hram() {
    let mut m = Mmu::new(&cart_with(&[]));
    m.write(0xC000, 0x77);
    m.write(0xC09F, 0x88);
    m.write(0xFF80, 0x5A);
    m.write(0xFF46, 0xC0);
    assert_eq!(m.read(0xFE00), 0xFF, "OAM blocked while DMA is active");
    assert_eq!(m.read(0xC000), 0xFF, "WRAM blocked during DMA");
    assert_eq!(m.read(0xFF80), 0x5A, "HRAM reachable during DMA");
    m.tick(4);
    assert_eq!(m.read(0xFE00), 0xFF, "still blocked during DMA");
    m.tick(636);
    assert_eq!(m.read(0xFE00), 0x77, "first byte landed after one M-cycle");
    assert_eq!(m.read(0xFE9F), 0x88, "160th byte after 160 M-cycles");
    assert_eq!(m.read(0xC000), 0x77, "WRAM reachable again");
}

/// DMA source quirk: $FE00 reads the WRAM mirror at $DE00 (and $FF00
/// reads $DF00), not OAM or IO (Mooneye oam_dma/sources-GS places its
/// patterns at $DE00/$DF00 for exactly this).
#[test]
fn dma_from_fe_reads_wram_mirror_not_oam() {
    let mut m = Mmu::new(&cart_with(&[]));
    m.write(0xDE00, 0x42);
    m.write(0xFE00, 0x99); // OAM contents must not be the source
    m.write(0xFF46, 0xFE);
    m.tick(640);
    assert_eq!(m.read(0xFE00), 0x42, "DMA $FE source is WRAM $DE00");
    m.write(0xDF00, 0x55);
    m.write(0xFF46, 0xFF);
    m.tick(640);
    assert_eq!(m.read(0xFE00), 0x55, "DMA $FF source is WRAM $DF00");
}
