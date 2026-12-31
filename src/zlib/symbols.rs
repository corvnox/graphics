// SPDX-License-Identifier: GPL-3.0-or-later

//! Canonical Huffman symbol decoding.

use super::bits::BitReader;
use super::constants::MAX_BITS;
use super::error::error;
use super::huffman::Huffman;
use crate::error::GraphicsError;

impl Huffman {
    /// Decodes one symbol from the bitstream.
    pub(super) fn decode(&self, reader: &mut BitReader<'_>) -> Result<u16, GraphicsError> {
        let mut code = 0u32;
        let mut first = 0u32;
        let mut index = 0usize;

        for length in 1..=MAX_BITS {
            code |= reader.read_bit()?;
            let count = u32::from(self.counts[length]);
            if code >= first && code - first < count {
                let slot = index + (code - first) as usize;
                return self
                    .symbols
                    .get(slot)
                    .copied()
                    .ok_or_else(|| error("invalid huffman symbol"));
            }
            index += count as usize;
            first = (first + count) << 1;
            code <<= 1;
        }

        Err(error("invalid huffman code"))
    }
}
