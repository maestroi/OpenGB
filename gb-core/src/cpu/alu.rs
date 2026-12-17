//! cpu/alu.rs — 8/16-bit ALU helpers. Each returns (result, flags) with
//! flags = Z<<7 | N<<6 | H<<5 | C<<4 (Pan Docs semantics, hand-computed).

/// ADD A,B: H from bit 3, C from bit 7.
pub fn add8(a: u8, b: u8) -> (u8, u8) {
    let r = a.wrapping_add(b);
    let h = (a & 0xF) + (b & 0xF) > 0xF;
    let c = a as u16 + b as u16 > 0xFF;
    (r, (h as u8) << 5 | (c as u8) << 4)
}

/// ADC A,B with carry-in. C = a+b overflow OR the wrapped sum plus C-in
/// passing $FF (both, never just one).
pub fn adc8(a: u8, b: u8, cin: bool) -> (u8, u8) {
    let (s, ov) = a.overflowing_add(b);
    let sum = s as u16 + cin as u16;
    let r = sum as u8;
    let h = ((a & 0xF) as u16) + ((b & 0xF) as u16) + cin as u16 > 0xF;
    let c = ov || sum > 0xFF;
    (r, (h as u8) << 5 | (c as u8) << 4)
}

/// SUB A,B: N=1; borrow flags.
pub fn sub8(a: u8, b: u8) -> (u8, u8) {
    let r = a.wrapping_sub(b);
    let h = (a & 0xF) < (b & 0xF);
    let c = a < b;
    (r, 0x40 | (h as u8) << 5 | (c as u8) << 4)
}

/// SBC A,B with borrow-in: A - B - C, borrow-in included in both borrows
/// (B+C can reach $100, so the u8 add would overflow in debug builds).
pub fn sbc8(a: u8, b: u8, bin: bool) -> (u8, u8) {
    let r = a.wrapping_sub(b).wrapping_sub(bin as u8);
    let h = ((a & 0xF) as u16) < ((b & 0xF) as u16) + bin as u16;
    let c = (a as u16) < (b as u16) + bin as u16;
    (r, 0x40 | (h as u8) << 5 | (c as u8) << 4)
}

/// CP A,B: like SUB but Z = (A == B) — set even when A is nonzero.
pub fn cp8(a: u8, b: u8) -> (u8, u8) {
    let (r, f) = sub8(a, b);
    (r, f | ((a == b) as u8) << 7)
}

pub fn and8(a: u8, b: u8) -> (u8, u8) {
    let r = a & b;
    (r, 0x20 | ((r == 0) as u8) << 7) // AND always sets H
}

pub fn xor8(a: u8, b: u8) -> (u8, u8) {
    let r = a ^ b;
    (r, ((r == 0) as u8) << 7)
}

pub fn or8(a: u8, b: u8) -> (u8, u8) {
    let r = a | b;
    (r, ((r == 0) as u8) << 7)
}

/// INC r: Z set, N=0, H from bit 3, C untouched.
pub fn inc8(a: u8) -> (u8, u8) {
    let r = a.wrapping_add(1);
    let h = (a & 0xF) + 1 > 0xF;
    (r, ((r == 0) as u8) << 7 | (h as u8) << 5)
}

/// DEC r: Z set, N=1, H from bit 3 borrow, C untouched.
pub fn dec8(a: u8) -> (u8, u8) {
    let r = a.wrapping_sub(1);
    let h = (a & 0xF) < 1;
    (r, 0x40 | ((r == 0) as u8) << 7 | (h as u8) << 5)
}

/// ADD HL,rr: H from bit 11, C from bit 15.
pub fn add_hl(hl: u16, v: u16) -> (u16, u8) {
    let s = hl as u32 + v as u32;
    let h = (hl & 0x0FFF) + (v & 0x0FFF) > 0x0FFF;
    let c = s > 0xFFFF;
    (s as u16, (h as u8) << 5 | (c as u8) << 4)
}

/// ADD SP,r8 (signed): the offset sign-extends into the 16-bit add; Z=0,
/// N=0, H/C from bit 3 / bit 7 of the low-byte add (r8's bits enter as an
/// unsigned byte — the upper byte never feeds the flags).
pub fn add_sp(sp: u16, r8: u8) -> (u16, u8) {
    let ext = if r8 & 0x80 != 0 {
        (r8 as u16) | 0xFF00
    } else {
        r8 as u16
    };
    let s = sp.wrapping_add(ext);
    let h = (sp & 0xF) + (r8 & 0xF) as u16 > 0xF;
    let c = (sp as u8) as u16 + r8 as u16 > 0xFF;
    (s, (h as u8) << 5 | (c as u8) << 4)
}

/// DAA: hardware semantics — verified against Blargg's 01-special CRC (all
/// 256x16 inputs) and SameBoy's implementation. The N=0 intermediate stays
/// 16-bit (the >$9F test sees the value after +6, which may exceed $FF);
/// with N=1 the -6 is masked to 8 bits (so its wrap never sets C) and a set
/// C subtracts $60 too. C is never cleared, only set (N=0: bit 8 of the
/// 16-bit result) or left alone (N=1).
pub fn daa(a: u8, n: bool, h: bool, c: bool) -> (u8, u8, bool) {
    let mut r = a as i16;
    if n {
        if h {
            r = (r - 6) & 0xFF;
        }
        if c {
            r -= 0x60;
        }
    } else {
        if h || (a & 0xF) > 9 {
            r += 6;
        }
        if c || r > 0x9F {
            r += 0x60;
        }
    }
    let co = if n { c } else { c || r >= 0x100 };
    let f = (((r & 0xFF) == 0) as u8) << 7 | ((n as u8) << 6) | ((co as u8) << 4);
    (r as u8, f, co)
}
