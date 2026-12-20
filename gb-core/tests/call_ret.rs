//! CALL / RET return addresses (M5a) against Pan Docs semantics: CALL nn
//! pushes the address of the instruction AFTER the 3-byte CALL and jumps to
//! nn; a taken conditional CALL behaves the same, an untaken one skips the
//! operand. Blargg's `01-special` shell is call/ret-driven and its failure
//! trace (return into the CALL's own operand bytes) pins this.

use gb_core::cartridge::Cartridge;
use gb_core::gb::Gb;

/// Minimal 32KB ROM-ONLY image with `code` at $0100 and a valid header.
fn synth_rom(code: &[u8]) -> Cartridge {
    let mut rom = vec![0u8; 0x8000];
    rom[0x147] = 0x00; // ROM ONLY
    rom[0x148] = 0x00; // 32KB
    rom[0x149] = 0x00; // no RAM
    rom[0x100..0x100 + code.len()].copy_from_slice(code);
    let mut x = 0u8;
    for &b in &rom[0x134..0x14D] {
        x = x.wrapping_sub(b).wrapping_sub(1);
    }
    rom[0x14D] = x;
    Cartridge::load(&rom).expect("valid synthetic cart")
}

#[test]
fn call_returns_to_the_instruction_after_it() {
    // $0100: CALL $0106; $0103: LD A,$AA; $0106: JR -2 (park the callee).
    // Correct: CALL pushes $0103, callee parks, ... here the callee IS the
    // parking spot, so instead: $0106: RET.
    // $0100: CD 06 01 (CALL $0106); $0103: 3E AA (LD A,$AA); $0106: C9 (RET).
    // CALL (24) + RET (16) + LD A (8) = 48 cycles -> A=$AA, PC=$0105.
    let mut gb = Gb::new(&synth_rom(&[0xCD, 0x06, 0x01, 0x3E, 0xAA, 0x00, 0xC9]));
    gb.step(48);
    let c = gb.cpu();
    assert_eq!(c.a, 0xAA, "the instruction after the CALL must run");
    assert_eq!(c.pc, 0x0105, "execution resumes at $0103, then $0105");
}

#[test]
fn call_pushes_the_exact_return_word() {
    // $0100: CALL $0105; callee: POP HL (the return word), store L/H at
    // $C001/$C000, park. Correct push = $0103 (address after the CALL):
    // $C001=$03, $C000=$01. Buggy push ($0101, after the opcode byte only)
    // gives $C001=$01.
    // 24 (CALL) + 12 (POP HL) + 4 + 16 + 4 + 16 = 76 cycles.
    let code = [
        0xCD, 0x05, 0x01, // CALL $0105
        0x3E, 0xAA, // $0103: LD A,$AA (the return point)
        0xE1, // $0105: POP HL
        0x7C, // $0106: LD A,H
        0xEA, 0x00, 0xC0, // $0107: LD ($C000),A
        0x7D, // $010A: LD A,L
        0xEA, 0x01, 0xC0, // $010B: LD ($C001),A
        0x18, 0xFE, // $010E: JR -2 (park)
    ];
    let mut gb = Gb::new(&synth_rom(&code));
    gb.step(76);
    assert_eq!(gb.mmu().read(0xC000), 0x01, "return word high byte");
    assert_eq!(
        gb.mmu().read(0xC001),
        0x03,
        "the pushed low byte must be the address after the CALL ($0103), \
         not the first operand byte ($0101)"
    );
}

#[test]
fn conditional_call_taken_and_untaken() {
    // Post-boot F=$B0: Z=1. $0100: CALL NZ $010A (untaken, skip 2 -> $0103);
    // $0103: CALL Z $010A (taken; pushes $0106); $010A: RET -> $0106.
    // 12 + 24 + 16 = 52 cycles -> PC=$0106.
    let code = [
        0xC4, 0x0A, 0x01, // CALL NZ $010A — untaken
        0xCC, 0x0A, 0x01, // CALL Z $010A — taken
        0x00, // $0106: NOP (return lands here)
        0x00, // $0107: NOP
        0x00, // $0108: NOP
        0x00, // $0109: NOP
        0xC9, // $010A: RET
    ];
    let mut gb = Gb::new(&synth_rom(&code));
    gb.step(52);
    assert_eq!(
        gb.cpu().pc,
        0x0106,
        "untaken CALL NZ skips its operand; taken CALL Z returns to $0106"
    );
}
