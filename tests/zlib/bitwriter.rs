// SPDX-License-Identifier: GPL-3.0-or-later

//! Minimal LSB-first bit writer for constructing test streams.

/// Minimal LSB-first bit writer used to construct hostile and edge streams.
pub(super) struct BitWriter {
    bytes: Vec<u8>,
    current: u8,
    used: u32,
}

impl BitWriter {
    pub(super) fn new() -> Self {
        Self {
            bytes: Vec::new(),
            current: 0,
            used: 0,
        }
    }

    pub(super) fn write_bit(&mut self, bit: u32) {
        if bit & 1 != 0 {
            self.current |= 1u8 << self.used;
        }
        self.used += 1;
        if self.used == 8 {
            self.bytes.push(self.current);
            self.current = 0;
            self.used = 0;
        }
    }

    pub(super) fn write_bits(&mut self, value: u32, count: u32) {
        for shift in 0..count {
            self.write_bit((value >> shift) & 1);
        }
    }

    pub(super) fn write_code(&mut self, code: u32, length: u32) {
        for shift in (0..length).rev() {
            self.write_bit((code >> shift) & 1);
        }
    }

    pub(super) fn align(&mut self) {
        if self.used != 0 {
            self.bytes.push(self.current);
            self.current = 0;
            self.used = 0;
        }
    }

    pub(super) fn write_aligned_bytes(&mut self, bytes: &[u8]) {
        self.align();
        self.bytes.extend_from_slice(bytes);
    }

    pub(super) fn finish(mut self, adler: u32) -> Vec<u8> {
        self.align();
        self.bytes.extend_from_slice(&adler.to_be_bytes());
        self.bytes
    }
}

pub(super) fn zlib_stream(bits: BitWriter, adler: u32) -> Vec<u8> {
    let mut stream = vec![0x78, 0x01];
    stream.extend_from_slice(&bits.finish(adler));
    stream
}
