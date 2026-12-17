//! cpu/alu.rs — 8/16-bit ALU helpers. Each returns (result, flags) with
//! flags = Z<<7 | N<<6 | H<<5 | C<<4 (Pan Docs semantics, hand-computed).

/// ADD A,B: H from bit 3, C from bit 7.
pub fn add8(a: u8, b: u8) -> (u8, u8) {
    let r = a.wrapping_add(b);
    let h = (a & 0xF) + (b & 0xF) > 0xF;
    let c = a as u16 + b as u16 > 0xFF;
    (r, (h as u8) << 5 | (c as u8) << 4)
}

/// ADC A,B with carry-in.
pub fn adc8(a: u8, b: u8, cin: bool) -> (u8, u8) {
    let (s, _t) = a.overflowing_add(b);
    let sum = s as u16 + cin as u16;
    let r = sum as u8;
    let h = (a & 0xF) as u16 + (b & 0xF) as u16 + cin as u16 > 0xF;
    let c = sum > 0xFF;
    (r, (h as u8) << 5 | (c as u8) << 4)
}

/// SUB A,B: N=1; borrow flags.
pub fn sub8(a: u8, b: u8) -> (u8, u8) {
    let r = a.wrapping_sub(b);
    let h = (a & 0xF) < (b & 0xF);
    let c = a < b;
    (r, 0x40 | (h as u8) << 5 | (c as u8) << 4)
}

/// SBC A,B with borrow-in.
pub fn sbc8(a: u8, b: u8, bin: bool) -> (u8, u8) {
    let b = b + bin as u8;
    sub8(a, b)
}

/// CP A,B: like SUB but Z is the only interesting flag (H/C still set).
pub fn cp8(a: u8, b: u8) -> (u8, u8) {
    sub8(a, b)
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

/// ADD SP,r8 (signed): Z=0, N=0, H/C from bit 3 / bit 7 of the low bytes.
pub fn add_sp(sp: u16, r8: u8) -> (u16, u8) {
    let lo = sp as u8;
    let hi = sp >> 8;
    let (lo2, f) = add8(lo, r8);
    let hi2 = hi.wrapping_add(((lo as u16 + r8 as u16) > 0xFF) as u16);
    (hi2 << 8 | lo2 as u16, f)
}

/// DAA: adjust A after add/sub. Returns (a, flags, carry_out).
pub fn daa(a: u8, n: bool, h: bool, c: bool) -> (u8, u8, bool) {
    let mut co = c;
    if !n {
        let mut adj = 0u8;
        if h || (a & 0xF) > 9 {
            adj |= 0x06;
        }
        if c || a > 0x99 {
            adj |= 0x60;
            co = true;
        }
        let r = a.wrapping_add(adj);
        (r, ((r == 0) as u8) << 7, co)
    } else {
        let mut adj = 0u8;
        if h || (a & 0xF) > 9 {
            adj |= 0x06;
        }
        if c {
            co = true;
        }
        let r = a.wrapping_sub(adj);
        (r, 0x40 | ((r == 0) as u8) << 7, co)
    }
}
