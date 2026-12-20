//! cpu/shifts.rs — CB-prefix rotates/shifts and bit ops (Pan Docs).

pub fn rlc(v: u8) -> (u8, bool) {
    let c = v & 0x80 != 0;
    (v << 1 | c as u8, c)
}

pub fn rrc(v: u8) -> (u8, bool) {
    let c = v & 1 != 0;
    (v >> 1 | (c as u8) << 7, c)
}

pub fn rl(v: u8, cin: bool) -> (u8, bool) {
    let c = v & 0x80 != 0;
    (v << 1 | cin as u8, c)
}

pub fn rr(v: u8, cin: bool) -> (u8, bool) {
    let c = v & 1 != 0;
    (v >> 1 | (cin as u8) << 7, c)
}

pub fn sla(v: u8) -> (u8, bool) {
    (v << 1, v & 0x80 != 0)
}

pub fn sra(v: u8) -> (u8, bool) {
    let c = v & 1 != 0;
    (v >> 1 | (v & 0x80), c)
}

pub fn srl(v: u8) -> (u8, bool) {
    (v >> 1, v & 1 != 0)
}

pub fn swap(v: u8) -> u8 {
    v.rotate_right(4)
}

pub fn bit(v: u8, b: u8) -> bool {
    v & (1 << b) != 0
}

pub fn res(v: u8, b: u8) -> u8 {
    v & !(1 << b)
}

pub fn set(v: u8, b: u8) -> u8 {
    v | (1 << b)
}
