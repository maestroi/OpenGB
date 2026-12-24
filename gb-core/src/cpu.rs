//! cpu.rs — LR35902 (Smach CPU) state and instruction execution. Cycle
//! counts follow Blargg's instr_timing verified table (the ROM's own
//! op_times/op_times_taken/cb_op_times, ×4 T-states); M6 pins them.
//! ALU/shift helpers live in alu.rs / shifts.rs.

mod alu;
mod shifts;

use crate::mmu::Mmu;

pub struct CpuState {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
    pub ime: bool,
    pub halted: bool,
    /// EI countdown: 2 just after EI, 1 after the next instruction, 0
    /// (IME on) after that one. DI/RETI reset it (see gb.rs).
    pub ei_delay: u8,
    /// A data access to a timer register ($FF04–$FF07) deferred by
    /// gb.rs: Blargg's mem_timing requires a read/write-only instruction
    /// to access on its last M-cycle and a read-modify-write to read
    /// next-to-last and write last (see `PendingAccess`).
    pending: Option<PendingAccess>,
}

/// A memory access deferred until `at` cycles into the instruction
/// that set it (gb.rs ticks to `at`, completes it, then ticks the
/// rest). Only timer-register accesses are deferred; every other
/// access still happens inside `exec_one`.
#[derive(Clone, Copy)]
pub struct PendingAccess {
    pub at: u32,
    pub kind: PendingKind,
}

#[derive(Clone, Copy)]
pub enum PendingKind {
    ReadA {
        addr: u16,
    },
    ReadAInc {
        addr: u16,
        delta: i8,
    },
    ReadR {
        addr: u16,
        r: u8,
    },
    Alu {
        addr: u16,
        op: u8,
    },
    Bit {
        addr: u16,
        op: u8,
    },
    ModifyRead {
        addr: u16,
        op: u8,
        write_at: u32,
        cb: bool,
    },
    Write {
        addr: u16,
        value: u8,
    },
    WriteInc {
        addr: u16,
        value: u8,
        delta: i8,
    },
    ModifyWrite {
        addr: u16,
        value: u8,
    },
}

fn is_timer(addr: u16) -> bool {
    (0xFF04..=0xFF07).contains(&addr)
}

/// Cycle a write lands, counting from the instruction start: the
/// first cycle of the last M-cycle, except TMA writes which land one
/// cycle earlier (the tma_write_reloading probe pins that).
fn write_at(total: u32, addr: u16) -> u32 {
    if addr == 0xFF06 {
        total - 5
    } else {
        total - 4
    }
}

impl Default for CpuState {
    fn default() -> Self {
        Self::new()
    }
}

impl CpuState {
    pub fn new() -> CpuState {
        CpuState {
            a: 0,
            f: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            sp: 0,
            pc: 0,
            ime: false,
            halted: false,
            ei_delay: 0,
            pending: None,
        }
    }

    /// Save-state payload (goal 3): registers, IME/halt/EI-delay and the
    /// deferred timer access, little-endian, in `state::Writer` order.
    pub fn write_state(&self, w: &mut crate::state::Writer) {
        w.u8(self.a);
        w.u8(self.f);
        w.u8(self.b);
        w.u8(self.c);
        w.u8(self.d);
        w.u8(self.e);
        w.u8(self.h);
        w.u8(self.l);
        w.u16(self.sp);
        w.u16(self.pc);
        w.bool(self.ime);
        w.bool(self.halted);
        w.u8(self.ei_delay);
        match self.pending {
            None => w.u8(0),
            Some(p) => {
                w.u8(1);
                w.u32(p.at);
                match p.kind {
                    PendingKind::ReadA { addr } => {
                        w.u8(0);
                        w.u16(addr);
                    }
                    PendingKind::ReadAInc { addr, delta } => {
                        w.u8(1);
                        w.u16(addr);
                        w.i8(delta);
                    }
                    PendingKind::ReadR { addr, r } => {
                        w.u8(2);
                        w.u16(addr);
                        w.u8(r);
                    }
                    PendingKind::Alu { addr, op } => {
                        w.u8(3);
                        w.u16(addr);
                        w.u8(op);
                    }
                    PendingKind::Bit { addr, op } => {
                        w.u8(4);
                        w.u16(addr);
                        w.u8(op);
                    }
                    PendingKind::ModifyRead {
                        addr,
                        op,
                        write_at,
                        cb,
                    } => {
                        w.u8(5);
                        w.u16(addr);
                        w.u8(op);
                        w.u32(write_at);
                        w.bool(cb);
                    }
                    PendingKind::Write { addr, value } => {
                        w.u8(6);
                        w.u16(addr);
                        w.u8(value);
                    }
                    PendingKind::WriteInc { addr, value, delta } => {
                        w.u8(7);
                        w.u16(addr);
                        w.u8(value);
                        w.i8(delta);
                    }
                    PendingKind::ModifyWrite { addr, value } => {
                        w.u8(8);
                        w.u16(addr);
                        w.u8(value);
                    }
                }
            }
        }
    }

    /// Restore from a `state::Reader`; a cut-off or unknown payload is an
    /// error, never a panic (M3 refuses bad states with one line).
    pub fn read_state(&mut self, r: &mut crate::state::Reader) -> Result<(), String> {
        self.a = r.u8()?;
        self.f = r.u8()?;
        self.b = r.u8()?;
        self.c = r.u8()?;
        self.d = r.u8()?;
        self.e = r.u8()?;
        self.h = r.u8()?;
        self.l = r.u8()?;
        self.sp = r.u16()?;
        self.pc = r.u16()?;
        self.ime = r.bool()?;
        self.halted = r.bool()?;
        self.ei_delay = r.u8()?;
        self.pending = match r.u8()? {
            0 => None,
            1 => {
                let at = r.u32()?;
                let kind = match r.u8()? {
                    0 => PendingKind::ReadA { addr: r.u16()? },
                    1 => PendingKind::ReadAInc {
                        addr: r.u16()?,
                        delta: r.i8()?,
                    },
                    2 => PendingKind::ReadR {
                        addr: r.u16()?,
                        r: r.u8()?,
                    },
                    3 => PendingKind::Alu {
                        addr: r.u16()?,
                        op: r.u8()?,
                    },
                    4 => PendingKind::Bit {
                        addr: r.u16()?,
                        op: r.u8()?,
                    },
                    5 => PendingKind::ModifyRead {
                        addr: r.u16()?,
                        op: r.u8()?,
                        write_at: r.u32()?,
                        cb: r.bool()?,
                    },
                    6 => PendingKind::Write {
                        addr: r.u16()?,
                        value: r.u8()?,
                    },
                    7 => PendingKind::WriteInc {
                        addr: r.u16()?,
                        value: r.u8()?,
                        delta: r.i8()?,
                    },
                    8 => PendingKind::ModifyWrite {
                        addr: r.u16()?,
                        value: r.u8()?,
                    },
                    n => return Err(format!("state: unknown pending access {n}")),
                };
                Some(PendingAccess { at, kind })
            }
            n => return Err(format!("state: unknown pending flag {n}")),
        };
        Ok(())
    }

    /// Take a deferred access, if the last instruction set one (gb.rs
    /// ticks to its `at` cycle, then completes it).
    pub fn take_pending(&mut self) -> Option<PendingAccess> {
        self.pending.take()
    }

    /// Queue a follow-up access (a read-modify-write's write-back).
    pub fn queue_pending(&mut self, p: PendingAccess) {
        self.pending = Some(p);
    }

    /// Perform a deferred access now; returns the follow-up access for
    /// a read-modify-write (its write-back), if any.
    pub fn complete_pending(&mut self, m: &mut Mmu, p: PendingAccess) -> Option<PendingAccess> {
        match p.kind {
            PendingKind::ReadA { addr } => self.a = m.read(addr),
            PendingKind::ReadAInc { addr, delta } => {
                let v = m.read(addr);
                let hl = self.hl().wrapping_add(delta as i16 as u16);
                self.set_pair(2, hl);
                self.a = v;
            }
            PendingKind::ReadR { addr, r } => {
                let v = m.read(addr);
                self.set_r(m, r, v);
            }
            PendingKind::Alu { addr, op } => {
                let src = m.read(addr);
                self.apply_alu(op, src);
            }
            PendingKind::Bit { addr, op } => {
                let v = m.read(addr);
                let set = shifts::bit(v, (op >> 3) & 7);
                self.set_f(!set, false, true, self.cf());
            }
            PendingKind::ModifyRead {
                addr,
                op,
                write_at,
                cb,
            } => {
                let v = m.read(addr);
                let new = if cb {
                    if (op >> 3) >= 16 {
                        // RES / SET: no flags change.
                        let b = (op >> 3) & 7;
                        if (op >> 3) < 24 {
                            shifts::res(v, b)
                        } else {
                            shifts::set(v, b)
                        }
                    } else {
                        let cin = self.cf();
                        let (r, c) = match op >> 3 {
                            0 => shifts::rlc(v),
                            1 => shifts::rrc(v),
                            2 => shifts::rl(v, cin),
                            3 => shifts::rr(v, cin),
                            4 => shifts::sla(v),
                            5 => shifts::sra(v),
                            6 => (shifts::swap(v), false),
                            _ => shifts::srl(v),
                        };
                        self.set_f(r == 0, false, false, c);
                        r
                    }
                } else if op == 0x34 {
                    let (r, fl) = alu::inc8(v);
                    let c = self.cf();
                    self.set_f(r == 0, false, fl & 0x20 != 0, c);
                    r
                } else {
                    let (r, fl) = alu::dec8(v);
                    let c = self.cf();
                    self.set_f(r == 0, true, fl & 0x20 != 0, c);
                    r
                };
                return Some(PendingAccess {
                    at: write_at,
                    kind: PendingKind::ModifyWrite { addr, value: new },
                });
            }
            PendingKind::Write { addr, value } => m.write(addr, value),
            PendingKind::WriteInc { addr, value, delta } => {
                m.write(addr, value);
                let hl = self.hl().wrapping_add(delta as i16 as u16);
                self.set_pair(2, hl);
            }
            PendingKind::ModifyWrite { addr, value } => m.write(addr, value),
        }
        None
    }

    fn bc(&self) -> u16 {
        (self.b as u16) << 8 | self.c as u16
    }
    fn de(&self) -> u16 {
        (self.d as u16) << 8 | self.e as u16
    }
    fn hl(&self) -> u16 {
        (self.h as u16) << 8 | self.l as u16
    }
    fn set_pair(&mut self, i: u8, v: u16) {
        match i {
            0 => {
                self.b = (v >> 8) as u8;
                self.c = v as u8;
            }
            1 => {
                self.d = (v >> 8) as u8;
                self.e = v as u8;
            }
            2 => {
                self.h = (v >> 8) as u8;
                self.l = v as u8;
            }
            _ => self.sp = v,
        }
    }
    fn pair(&self, i: u8) -> u16 {
        match i {
            0 => self.bc(),
            1 => self.de(),
            2 => self.hl(),
            _ => self.sp,
        }
    }

    fn zf(&self) -> bool {
        self.f & 0x80 != 0
    }
    fn nf(&self) -> bool {
        self.f & 0x40 != 0
    }
    fn hf(&self) -> bool {
        self.f & 0x20 != 0
    }
    fn cf(&self) -> bool {
        self.f & 0x10 != 0
    }
    /// F = Z<<7 | N<<6 | H<<5 | C<<4 (lower nibble always 0).
    fn set_f(&mut self, z: bool, n: bool, h: bool, c: bool) {
        self.f = (z as u8) << 7 | (n as u8) << 6 | (h as u8) << 5 | (c as u8) << 4;
    }

    fn fetch8(&mut self, m: &mut Mmu) -> u8 {
        let v = m.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }
    fn fetch16(&mut self, m: &mut Mmu) -> u16 {
        let lo = self.fetch8(m) as u16;
        let hi = self.fetch8(m) as u16;
        lo | hi << 8
    }

    /// Register operand 0=B 1=C 2=D 3=E 4=H 5=L 6=(HL) 7=A.
    fn get_r(&self, m: &Mmu, i: u8) -> u8 {
        match i {
            0 => self.b,
            1 => self.c,
            2 => self.d,
            3 => self.e,
            4 => self.h,
            5 => self.l,
            6 => m.read(self.hl()),
            _ => self.a,
        }
    }
    fn set_r(&mut self, m: &mut Mmu, i: u8, v: u8) {
        match i {
            0 => self.b = v,
            1 => self.c = v,
            2 => self.d = v,
            3 => self.e = v,
            4 => self.h = v,
            5 => self.l = v,
            6 => m.write(self.hl(), v),
            _ => self.a = v,
        }
    }

    /// Condition of a conditional op (JR/JP/CALL/RET): cc = bits 4-3.
    fn cond(&self, op: u8) -> bool {
        match (op >> 3) & 3 {
            0 => !self.zf(), // NZ
            1 => self.zf(),  // Z
            2 => !self.cf(), // NC
            _ => self.cf(),  // C
        }
    }

    pub fn push16(&mut self, m: &mut Mmu, v: u16) {
        self.sp = self.sp.wrapping_sub(1);
        m.write(self.sp, (v >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        m.write(self.sp, v as u8);
    }
    pub fn pop16(&mut self, m: &mut Mmu) -> u16 {
        let lo = m.read(self.sp);
        let hi = m.read(self.sp.wrapping_add(1));
        self.sp = self.sp.wrapping_add(2);
        lo as u16 | (hi as u16) << 8
    }
    pub fn push8(&mut self, m: &mut Mmu, v: u8) {
        self.sp = self.sp.wrapping_sub(1);
        m.write(self.sp, v);
    }
    pub fn pop8(&mut self, m: &mut Mmu) -> u8 {
        let v = m.read(self.sp);
        self.sp = self.sp.wrapping_add(1);
        v
    }

    fn jr(&mut self, m: &mut Mmu, taken: bool) -> u32 {
        let r = self.fetch8(m) as i8 as i32;
        if taken {
            self.pc = (self.pc as i32 + r) as u16;
            12
        } else {
            8
        }
    }

    /// ALU op 0x80–0xBF: group = bits 5-3, source register = bits 2-0.
    fn alu_op(&mut self, m: &mut Mmu, op: u8) -> u32 {
        if (op & 7) == 6 && is_timer(self.hl()) {
            // Read on the last M-cycle (mem_timing); apply on completion.
            self.pending = Some(PendingAccess {
                at: 7,
                kind: PendingKind::Alu {
                    addr: self.hl(),
                    op,
                },
            });
            return 8;
        }
        let src = self.get_r(m, op & 7);
        self.apply_alu(op, src);
        if (op & 7) == 6 {
            8
        } else {
            4
        }
    }

    /// Apply an ALU op with a known source value (flags as before).
    fn apply_alu(&mut self, op: u8, src: u8) {
        let a = self.a;
        let cf = self.cf();
        let (r, fl, co) = match (op >> 3) & 7 {
            0 => {
                let (r, f) = alu::add8(a, src);
                (r, f, f & 0x10 != 0)
            }
            1 => {
                let (r, f) = alu::adc8(a, src, cf);
                (r, f, f & 0x10 != 0)
            }
            2 => {
                let (r, f) = alu::sub8(a, src);
                (r, f, f & 0x10 != 0)
            }
            3 => {
                let (r, f) = alu::sbc8(a, src, cf);
                (r, f, f & 0x10 != 0)
            }
            4 => {
                let (r, f) = alu::and8(a, src);
                (r, f, false)
            }
            5 => {
                let (r, f) = alu::xor8(a, src);
                (r, f, false)
            }
            6 => {
                let (r, f) = alu::or8(a, src);
                (r, f, false)
            }
            _ => {
                let (_, f) = alu::cp8(a, src);
                (a, f, f & 0x10 != 0)
            }
        };
        self.a = r;
        let z = if (op >> 3) & 7 == 7 {
            fl & 0x80 != 0
        } else {
            r == 0
        };
        let n = fl & 0x40 != 0;
        let h = fl & 0x20 != 0;
        let c = if (op >> 3) & 7 == 7 {
            fl & 0x10 != 0
        } else {
            co
        };
        self.set_f(z, n, h, c);
    }

    /// Execute one instruction; returns cycles consumed.
    pub fn exec_one(&mut self, m: &mut Mmu) -> u32 {
        let op = self.fetch8(m);
        match op {
            0x00 => 4, // NOP
            0x01 | 0x11 | 0x21 | 0x31 => {
                let v = self.fetch16(m);
                self.set_pair((op >> 4) & 3, v);
                12
            }
            0x02 => {
                let v = self.a;
                if is_timer(self.bc()) {
                    self.pending = Some(PendingAccess {
                        at: write_at(8, self.bc()),
                        kind: PendingKind::Write {
                            addr: self.bc(),
                            value: v,
                        },
                    });
                } else {
                    m.write(self.bc(), v);
                }
                8
            }
            0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x3E => {
                let i = (op >> 3) & 7;
                let v = self.fetch8(m);
                self.set_r(m, i, v);
                8
            }
            0x36 => {
                // LD (HL),n: the memory write makes it 12 (Blargg's table)
                let v = self.fetch8(m);
                if is_timer(self.hl()) {
                    self.pending = Some(PendingAccess {
                        at: write_at(12, self.hl()),
                        kind: PendingKind::Write {
                            addr: self.hl(),
                            value: v,
                        },
                    });
                } else {
                    self.set_r(m, 6, v);
                }
                12
            }
            0x0A => {
                if is_timer(self.bc()) {
                    self.pending = Some(PendingAccess {
                        at: 7,
                        kind: PendingKind::ReadA { addr: self.bc() },
                    });
                } else {
                    self.a = m.read(self.bc());
                }
                8
            }
            0x12 => {
                let v = self.a;
                if is_timer(self.de()) {
                    self.pending = Some(PendingAccess {
                        at: write_at(8, self.de()),
                        kind: PendingKind::Write {
                            addr: self.de(),
                            value: v,
                        },
                    });
                } else {
                    m.write(self.de(), v);
                }
                8
            }
            0x1A => {
                if is_timer(self.de()) {
                    self.pending = Some(PendingAccess {
                        at: 7,
                        kind: PendingKind::ReadA { addr: self.de() },
                    });
                } else {
                    self.a = m.read(self.de());
                }
                8
            }
            0x03 | 0x0B | 0x13 | 0x1B | 0x23 | 0x2B | 0x33 | 0x3B => {
                let i = (op >> 4) & 3;
                let v = self.pair(i);
                let d = if op & 8 == 0 {
                    v.wrapping_add(1)
                } else {
                    v.wrapping_sub(1)
                };
                self.set_pair(i, d);
                8
            }
            0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x34 | 0x3C => {
                let i = (op >> 3) & 7;
                if i == 6 && is_timer(self.hl()) {
                    // Read next-to-last M-cycle, write last.
                    self.pending = Some(PendingAccess {
                        at: 4,
                        kind: PendingKind::ModifyRead {
                            addr: self.hl(),
                            op,
                            write_at: 8,
                            cb: false,
                        },
                    });
                    return 12;
                }
                let v = self.get_r(m, i);
                let (r, fl) = alu::inc8(v);
                self.set_r(m, i, r);
                let c = self.cf();
                self.set_f(r == 0, false, fl & 0x20 != 0, c);
                if i == 6 {
                    12
                } else {
                    4
                }
            }
            0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x35 | 0x3D => {
                let i = (op >> 3) & 7;
                if i == 6 && is_timer(self.hl()) {
                    self.pending = Some(PendingAccess {
                        at: 4,
                        kind: PendingKind::ModifyRead {
                            addr: self.hl(),
                            op,
                            write_at: 8,
                            cb: false,
                        },
                    });
                    return 12;
                }
                let v = self.get_r(m, i);
                let (r, fl) = alu::dec8(v);
                self.set_r(m, i, r);
                let c = self.cf();
                self.set_f(r == 0, true, fl & 0x20 != 0, c);
                if i == 6 {
                    12
                } else {
                    4
                }
            }
            0x08 => {
                let a = self.fetch16(m);
                let sp = self.sp;
                m.write(a, sp as u8);
                m.write(a.wrapping_add(1), (sp >> 8) as u8);
                20
            }
            0x09 | 0x19 | 0x29 | 0x39 => {
                let v = self.pair((op >> 4) & 3);
                let (hl, fl) = alu::add_hl(self.hl(), v);
                self.set_pair(2, hl);
                self.set_f(self.zf(), false, fl & 0x20 != 0, fl & 0x10 != 0);
                8
            }
            0x10 => {
                // STOP: on a colour console with the speed switch armed it
                // toggles the CPU speed and the CPU stops for 2050
                // M-cycles (Pan Docs $FF4D); elsewhere the button wait is
                // a no-op here.
                if m.cgb() {
                    // The pause branch of `run_one` holds the CPU (no
                    // instruction runs, DIV frozen) and execution resumes at
                    // the next instruction when it ends — STOP is not HALT.
                    m.stop();
                }
                4
            }
            0x18 => self.jr(m, true),
            0x20 => self.jr(m, !self.zf()),
            0x28 => self.jr(m, self.zf()),
            0x30 => self.jr(m, !self.cf()),
            0x38 => self.jr(m, self.cf()),
            0x22 => {
                let hl = self.hl();
                if is_timer(hl) {
                    self.pending = Some(PendingAccess {
                        at: write_at(8, hl),
                        kind: PendingKind::WriteInc {
                            addr: hl,
                            value: self.a,
                            delta: 1,
                        },
                    });
                } else {
                    m.write(hl, self.a);
                    self.set_pair(2, hl.wrapping_add(1));
                }
                8
            }
            0x32 => {
                let hl = self.hl();
                if is_timer(hl) {
                    self.pending = Some(PendingAccess {
                        at: write_at(8, hl),
                        kind: PendingKind::WriteInc {
                            addr: hl,
                            value: self.a,
                            delta: -1,
                        },
                    });
                } else {
                    m.write(hl, self.a);
                    self.set_pair(2, hl.wrapping_sub(1));
                }
                8
            }
            0x2A => {
                let hl = self.hl();
                if is_timer(hl) {
                    self.pending = Some(PendingAccess {
                        at: 7,
                        kind: PendingKind::ReadAInc { addr: hl, delta: 1 },
                    });
                } else {
                    let v = m.read(hl);
                    self.set_pair(2, hl.wrapping_add(1));
                    self.a = v;
                }
                8
            }
            0x3A => {
                let hl = self.hl();
                if is_timer(hl) {
                    self.pending = Some(PendingAccess {
                        at: 7,
                        kind: PendingKind::ReadAInc {
                            addr: hl,
                            delta: -1,
                        },
                    });
                } else {
                    let v = m.read(hl);
                    self.set_pair(2, hl.wrapping_sub(1));
                    self.a = v;
                }
                8
            }
            0x27 => {
                let (r, fl, co) = alu::daa(self.a, self.nf(), self.hf(), self.cf());
                self.a = r;
                self.set_f(r == 0, fl & 0x40 != 0, false, co);
                4
            }
            0x2F => {
                self.a = !self.a;
                self.set_f(self.zf(), true, true, self.cf());
                4
            }
            0x37 => {
                self.set_f(self.zf(), false, false, true);
                4
            }
            0x3F => {
                self.set_f(self.zf(), false, false, !self.cf());
                4
            }
            0x40..=0x75 | 0x77..=0x7F => {
                // 01 rrr sss: rrr (bits 3–5) = destination, sss (bits 0–2) = source.
                // A (HL) operand on either side costs 4 more cycles (Blargg's
                // table: LD [HL],r and LD r,[HL] = 8).
                let dst = (op >> 3) & 7;
                if dst == 6 && (op & 7) != 6 && is_timer(self.hl()) {
                    self.pending = Some(PendingAccess {
                        at: write_at(8, self.hl()),
                        kind: PendingKind::Write {
                            addr: self.hl(),
                            value: self.get_r(m, op & 7),
                        },
                    });
                } else if (op & 7) == 6 && dst != 6 && is_timer(self.hl()) {
                    self.pending = Some(PendingAccess {
                        at: 7,
                        kind: PendingKind::ReadR {
                            addr: self.hl(),
                            r: dst,
                        },
                    });
                } else {
                    let src = self.get_r(m, op & 7);
                    self.set_r(m, dst, src);
                }
                if dst == 6 || (op & 7) == 6 {
                    8
                } else {
                    4
                }
            }
            0x76 => {
                self.halted = true;
                4
            }
            0x80..=0xBF => self.alu_op(m, op),
            0xC0 | 0xC8 | 0xD0 | 0xD8 => {
                if self.cond(op) {
                    let v = self.pop16(m);
                    self.pc = v;
                    20
                } else {
                    8
                }
            }
            0xC9 => {
                let v = self.pop16(m);
                self.pc = v;
                16
            }
            0xD9 => {
                // RETI: Pan Docs "IME": "same as ei immediately followed by
                // ret" — pop the PC the interrupt's call-like service pushed
                // (PC only; flags were never saved) and re-enable interrupts.
                let v = self.pop16(m);
                self.pc = v;
                self.ime = true;
                self.ei_delay = 0;
                16
            }
            0xC1 | 0xD1 | 0xE1 => {
                let v = self.pop16(m);
                self.set_pair((op >> 4) & 3, v);
                12
            }
            0xF1 => {
                // POP AF: A from the high byte, F from the low byte with its
                // lower nibble read as 0 (Pan Docs: F's lower 4 bits are
                // always 0).
                let v = self.pop16(m);
                self.a = (v >> 8) as u8;
                self.f = (v as u8) & 0xF0;
                12
            }
            0xC2 | 0xCA | 0xD2 | 0xDA => {
                if self.cond(op) {
                    self.pc = self.fetch16(m);
                    16
                } else {
                    self.pc = self.pc.wrapping_add(2);
                    12
                }
            }
            0xC3 => {
                self.pc = self.fetch16(m);
                16
            }
            0xC4 | 0xCC | 0xD4 | 0xDC => {
                if self.cond(op) {
                    // Push the address AFTER the whole 3-byte CALL, then jump.
                    let target = self.fetch16(m);
                    self.push16(m, self.pc);
                    self.pc = target;
                    24
                } else {
                    self.pc = self.pc.wrapping_add(2);
                    12
                }
            }
            0xCD => {
                let target = self.fetch16(m);
                self.push16(m, self.pc);
                self.pc = target;
                24
            }
            0xC5 | 0xD5 | 0xE5 => {
                let v = self.pair((op >> 4) & 3);
                self.push16(m, v);
                16
            }
            0xF5 => {
                // PUSH AF: A then F on the stack (not the SP pair index).
                let v = (self.a as u16) << 8 | self.f as u16;
                self.push16(m, v);
                16
            }
            0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
                let v = self.fetch8(m);
                let a = self.a;
                let (r, fl, co) = match (op >> 3) & 7 {
                    0 => {
                        let (r, f) = alu::add8(a, v);
                        (r, f, f & 0x10 != 0)
                    }
                    1 => {
                        let (r, f) = alu::adc8(a, v, self.cf());
                        (r, f, f & 0x10 != 0)
                    }
                    2 => {
                        let (r, f) = alu::sub8(a, v);
                        (r, f, f & 0x10 != 0)
                    }
                    3 => {
                        let (r, f) = alu::sbc8(a, v, self.cf());
                        (r, f, f & 0x10 != 0)
                    }
                    4 => {
                        let (r, f) = alu::and8(a, v);
                        (r, f, false)
                    }
                    5 => {
                        let (r, f) = alu::xor8(a, v);
                        (r, f, false)
                    }
                    6 => {
                        let (r, f) = alu::or8(a, v);
                        (r, f, false)
                    }
                    _ => {
                        let (_, f) = alu::cp8(a, v);
                        (a, f, f & 0x10 != 0)
                    }
                };
                self.a = r;
                let z = if (op >> 3) & 7 == 7 {
                    fl & 0x80 != 0
                } else {
                    r == 0
                };
                self.set_f(z, fl & 0x40 != 0, fl & 0x20 != 0, co);
                8
            }
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                let ret = self.pc;
                self.push16(m, ret);
                self.pc = (op & 0x38) as u16; // RST vector: op & 0b11_1000
                16
            }
            0xE0 => {
                // LDH (a8),A: 12 (Blargg's table: 3 M-cycles)
                let n = self.fetch8(m);
                let addr = 0xFF00 | n as u16;
                if is_timer(addr) {
                    self.pending = Some(PendingAccess {
                        at: write_at(12, addr),
                        kind: PendingKind::Write {
                            addr,
                            value: self.a,
                        },
                    });
                } else {
                    m.write(addr, self.a);
                }
                12
            }
            0xF0 => {
                // LDH A,(a8): 12 (Blargg's table: 3 M-cycles).
                let n = self.fetch8(m);
                let addr = 0xFF00 | n as u16;
                if is_timer(addr) || addr == 0xFF0F {
                    // IF reads defer like timer reads: instr_timing's
                    // init_timer reads IF right after a TIMA write and
                    // the overflow lands inside the read instruction.
                    self.pending = Some(PendingAccess {
                        at: 11,
                        kind: PendingKind::ReadA { addr },
                    });
                } else {
                    self.a = m.read(addr);
                }
                12
            }
            0xE2 => {
                let addr = 0xFF00 | self.c as u16;
                if is_timer(addr) {
                    self.pending = Some(PendingAccess {
                        at: write_at(8, addr),
                        kind: PendingKind::Write {
                            addr,
                            value: self.a,
                        },
                    });
                } else {
                    m.write(addr, self.a);
                }
                8
            }
            0xF2 => {
                let addr = 0xFF00 | self.c as u16;
                if is_timer(addr) || addr == 0xFF0F {
                    self.pending = Some(PendingAccess {
                        at: 7,
                        kind: PendingKind::ReadA { addr },
                    });
                } else {
                    self.a = m.read(addr);
                }
                8
            }
            0xE8 => {
                let r8 = self.fetch8(m);
                let (sp, fl) = alu::add_sp(self.sp, r8);
                self.sp = sp;
                self.set_f(false, false, fl & 0x20 != 0, fl & 0x10 != 0);
                16
            }
            0xE9 => {
                self.pc = self.hl();
                4
            }
            0xEA => {
                let a = self.fetch16(m);
                if is_timer(a) {
                    self.pending = Some(PendingAccess {
                        at: write_at(16, a),
                        kind: PendingKind::Write {
                            addr: a,
                            value: self.a,
                        },
                    });
                } else {
                    m.write(a, self.a);
                }
                16
            }
            0xFA => {
                let a = self.fetch16(m);
                if is_timer(a) {
                    self.pending = Some(PendingAccess {
                        at: 15,
                        kind: PendingKind::ReadA { addr: a },
                    });
                } else {
                    self.a = m.read(a);
                }
                16
            }
            0xF3 => {
                // DI disables immediately and cancels a pending EI
                // (Pan Docs "IME": EI followed by DI enables nothing).
                self.ime = false;
                self.ei_delay = 0;
                4
            }
            0xF8 => {
                // LD HL,SP+r8: HL gets SP + signed(r8); SP itself is NOT
                // touched; flags from the low-byte add (add_sp).
                let r8 = self.fetch8(m);
                let (hl, fl) = alu::add_sp(self.sp, r8);
                self.set_pair(2, hl);
                self.set_f(false, false, fl & 0x20 != 0, fl & 0x10 != 0);
                12
            }
            0xF9 => {
                self.sp = self.hl();
                8
            }
            0xFB => {
                // EI's effect is delayed one instruction: gb.rs counts
                // down after each executed instruction (2 = EI itself,
                // then the following one). A second EI while one is
                // already pending does not restart the delay
                // (Mooneye ei_sequence: dispatch after the 2nd EI).
                if self.ei_delay == 0 {
                    self.ei_delay = 2;
                }
                4
            }
            0x07 => {
                // RLCA: rotate left, bit 7 -> bit 0 and C; Z/N/H cleared.
                let c = self.a & 0x80 != 0;
                self.a = self.a.rotate_left(1);
                self.set_f(false, false, false, c);
                4
            }
            0x0F => {
                // RRCA: rotate right, bit 0 -> bit 7 and C.
                let c = self.a & 1 != 0;
                self.a = self.a.rotate_right(1);
                self.set_f(false, false, false, c);
                4
            }
            0x17 => {
                // RLA: rotate left through C (old C -> bit 0, bit 7 -> C).
                let c = self.a & 0x80 != 0;
                let cin = self.cf();
                self.a = (self.a << 1) | cin as u8;
                self.set_f(false, false, false, c);
                4
            }
            0x1F => {
                // RRA: rotate right through C (old C -> bit 7, bit 0 -> C).
                let c = self.a & 1 != 0;
                let cin = self.cf();
                self.a = (self.a >> 1) | (cin as u8) << 7;
                self.set_f(false, false, false, c);
                4
            }
            0xCB => self.exec_cb(m),
            _ => 4, // unused opcode: treat as NOP (none of the M3a carts use them)
        }
    }

    /// CB prefix: rotates/shifts, BIT, RES, SET.
    fn exec_cb(&mut self, m: &mut Mmu) -> u32 {
        let op = self.fetch8(m);
        let i = op & 7;
        // (HL) forms: rotates/RES/SET = 16 (4 M-cycles, Blargg's table)
        let hl_cycles = if i == 6 { 16 } else { 8 };
        if i == 6 && is_timer(self.hl()) && (op >> 3) < 16 {
            // Read-modify-write: read next-to-last M-cycle, write last.
            self.pending = Some(PendingAccess {
                at: 8,
                kind: PendingKind::ModifyRead {
                    addr: self.hl(),
                    op,
                    write_at: 12,
                    cb: true,
                },
            });
            return 16;
        }
        if i == 6 && is_timer(self.hl()) && (op >> 3) >= 16 {
            self.pending = Some(PendingAccess {
                at: 8,
                kind: PendingKind::ModifyRead {
                    addr: self.hl(),
                    op,
                    write_at: 12,
                    cb: true,
                },
            });
            return 16;
        }
        match op >> 3 {
            0..=7 => {
                // 0 RLC, 1 RRC, 2 RL, 3 RR, 4 SLA, 5 SRA, 6 SWAP, 7 SRL
                let v = self.get_r(m, i);
                let cin = self.cf();
                let (r, c) = match op >> 3 {
                    0 => shifts::rlc(v),
                    1 => shifts::rrc(v),
                    2 => shifts::rl(v, cin),
                    3 => shifts::rr(v, cin),
                    4 => shifts::sla(v),
                    5 => shifts::sra(v),
                    6 => (shifts::swap(v), false),
                    _ => shifts::srl(v),
                };
                self.set_r(m, i, r);
                if (op >> 3) != 6 {
                    self.set_f(r == 0, false, false, c);
                } else {
                    // SWAP: Z set, N/H/C all reset (Pan Docs "CB prefix").
                    self.set_f(r == 0, false, false, false);
                }
                hl_cycles
            }
            8..=15 => {
                // BIT b,r
                if i == 6 && is_timer(self.hl()) {
                    self.pending = Some(PendingAccess {
                        at: 11,
                        kind: PendingKind::Bit {
                            addr: self.hl(),
                            op,
                        },
                    });
                    return 12;
                }
                let b = (op >> 3) & 7;
                let v = self.get_r(m, i);
                let set = shifts::bit(v, b);
                self.set_f(!set, false, true, self.cf());
                if i == 6 {
                    12
                } else {
                    8
                }
            }
            16..=23 => {
                // RES b,r
                let b = (op >> 3) & 7;
                let v = self.get_r(m, i);
                self.set_r(m, i, shifts::res(v, b));
                hl_cycles
            }
            _ => {
                // SET b,r
                let b = (op >> 3) & 7;
                let v = self.get_r(m, i);
                self.set_r(m, i, shifts::set(v, b));
                hl_cycles
            }
        }
    }
}
