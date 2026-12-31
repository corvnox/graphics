// SPDX-License-Identifier: GPL-3.0-or-later

//! Incremental Adler-32 checksum calculation.

/// Incremental Adler-32 checksum calculator.
pub(super) struct Adler32 {
    low: u32,
    high: u32,
}

impl Adler32 {
    /// Creates the checksum state for an empty message.
    pub(super) fn new() -> Self {
        Self { low: 1, high: 0 }
    }

    /// Adds one byte to the checksum.
    pub(super) fn update(&mut self, byte: u8) {
        const MODULUS: u32 = 65_521;
        self.low += u32::from(byte);
        if self.low >= MODULUS {
            self.low -= MODULUS;
        }
        self.high += self.low;
        if self.high >= MODULUS {
            self.high -= MODULUS;
        }
    }

    /// Returns the final checksum value.
    pub(super) fn finish(&self) -> u32 {
        (self.high << 16) | self.low
    }
}
