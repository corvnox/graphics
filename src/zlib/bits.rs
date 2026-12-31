// SPDX-License-Identifier: GPL-3.0-or-later

//! LSB-first DEFLATE bit reader.

use super::error::error;
use crate::error::GraphicsError;

/// LSB-first bit reader over a byte slice.
pub(super) struct BitReader<'a> {
    data: &'a [u8],
    bit_pos: usize,
}

impl<'a> BitReader<'a> {
    /// Creates a reader positioned at the first bit of `data`.
    pub(super) fn new(data: &'a [u8]) -> Self {
        Self { data, bit_pos: 0 }
    }

    /// Reads a single bit, returning zero or one.
    pub(super) fn read_bit(&mut self) -> Result<u32, GraphicsError> {
        let byte_index = self.bit_pos >> 3;
        let bit_index = self.bit_pos & 7;
        let Some(&byte) = self.data.get(byte_index) else {
            return Err(error("deflate stream is truncated"));
        };
        self.bit_pos += 1;
        Ok(u32::from((byte >> bit_index) & 1))
    }

    /// Reads `count` bits in LSB-first order.
    pub(super) fn read_bits(&mut self, count: u32) -> Result<u32, GraphicsError> {
        let mut value = 0u32;
        for shift in 0..count {
            value |= self.read_bit()? << shift;
        }
        Ok(value)
    }

    /// Discards bits up to the next byte boundary.
    pub(super) fn align_to_byte(&mut self) {
        self.bit_pos = (self.bit_pos + 7) & !7;
    }

    /// Reads one byte at a byte-aligned position.
    pub(super) fn read_aligned_byte(&mut self) -> Result<u8, GraphicsError> {
        if self.bit_pos & 7 != 0 {
            return Err(error("internal deflate alignment error"));
        }
        let byte_index = self.bit_pos >> 3;
        let Some(&byte) = self.data.get(byte_index) else {
            return Err(error("deflate stream is truncated"));
        };
        self.bit_pos += 8;
        Ok(byte)
    }

    /// Returns how many bytes remain after the current position.
    ///
    /// The reader must be byte-aligned before calling this method.
    pub(super) fn remaining_bytes(&self) -> Result<usize, GraphicsError> {
        if self.bit_pos & 7 != 0 {
            return Err(error("internal deflate alignment error"));
        }
        let byte_index = self.bit_pos >> 3;
        self.data
            .len()
            .checked_sub(byte_index)
            .ok_or_else(|| error("internal deflate position overflow"))
    }
}
