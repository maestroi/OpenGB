//! state.rs — the save-state payload: little-endian byte encoding of the
//! machine's whole moment (GOAL.md "A state holds everything that decides
//! what happens next"). Pure byte in/out — the file format (magic, version,
//! atomic write) lives in `opengb`; this module only turns `CpuState`,
//! `Mmu` and `Ppu` into bytes and back, so a state of another game, a
//! cut-off file or changed bytes is refused here with one line (M3).

/// Little-endian writer for the state payload.
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub fn i8(&mut self, v: i8) {
        self.0.push(v as u8);
    }
    pub fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn bool(&mut self, v: bool) {
        self.0.push(u8::from(v));
    }
    pub fn bytes(&mut self, v: &[u8]) {
        self.0.extend_from_slice(v);
    }
    /// Little-endian u16 slice (the CGB picture, M4).
    pub fn bytes16(&mut self, v: &[u16]) {
        for &x in v {
            self.u16(x);
        }
    }
    /// Length-prefixed byte vector (u32 length, then the bytes).
    pub fn vec(&mut self, v: &[u8]) {
        self.u32(v.len() as u32);
        self.bytes(v);
    }
}

/// Little-endian reader for the state payload; every read past the end is
/// an error (a cut-off file is refused, never a panic).
pub struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    pub fn new(b: &'a [u8]) -> Reader<'a> {
        Reader { b, i: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.i + n > self.b.len() {
            return Err("state file is cut off".to_string());
        }
        let s = &self.b[self.i..self.i + n];
        self.i += n;
        Ok(s)
    }

    pub fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    pub fn i8(&mut self) -> Result<i8, String> {
        Ok(self.u8()? as i8)
    }
    pub fn u16(&mut self) -> Result<u16, String> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }
    pub fn u32(&mut self) -> Result<u32, String> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    pub fn bool(&mut self) -> Result<bool, String> {
        Ok(self.u8()? != 0)
    }
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        self.take(n)
    }
    /// Little-endian u16 slice (the CGB picture, M4).
    pub fn bytes16(&mut self, n: usize) -> Result<Vec<u16>, String> {
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(self.u16()?);
        }
        Ok(out)
    }
    pub fn vec(&mut self) -> Result<Vec<u8>, String> {
        let n = self.u32()? as usize;
        Ok(self.bytes(n)?.to_vec())
    }
    /// True when every byte of the payload has been read.
    pub fn done(&self) -> bool {
        self.i == self.b.len()
    }
}
