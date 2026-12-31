// SPDX-License-Identifier: GPL-3.0-or-later

//! Canonical Huffman decoding table construction.

use alloc::vec;
use alloc::vec::Vec;

use super::constants::MAX_BITS;
use super::error::error;
use crate::error::GraphicsError;

/// Role of a Huffman table, used to apply the relevant completeness rule.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TableKind {
    /// Code-length alphabet for dynamic block headers.
    CodeLength,
    /// Literal/length alphabet for DEFLATE symbols.
    LiteralLength,
    /// Distance alphabet for backreferences.
    Distance,
}

/// Canonical Huffman decoding table.
pub(super) struct Huffman {
    /// Number of symbols for each code length, indexed by length.
    pub(super) counts: [u16; MAX_BITS + 1],
    /// Symbols ordered by canonical code (length, then symbol value).
    pub(super) symbols: Vec<u16>,
}

impl Huffman {
    /// Validates `lengths` and builds a canonical decoding table.
    pub(super) fn build(lengths: &[u8], kind: TableKind) -> Result<Self, GraphicsError> {
        let mut counts = [0u16; MAX_BITS + 1];
        let mut used = 0usize;
        for &length in lengths {
            let length_index = usize::from(length);
            if length_index > MAX_BITS {
                return Err(error("huffman code length exceeds 15"));
            }
            if length_index != 0 {
                used += 1;
            }
            counts[length_index] = counts[length_index]
                .checked_add(1)
                .ok_or_else(|| error("huffman symbol count overflow"))?;
        }

        if used == 0 {
            return if kind == TableKind::Distance {
                Ok(Self {
                    counts,
                    symbols: Vec::new(),
                })
            } else {
                Err(error("empty huffman table"))
            };
        }

        let mut remaining = 1i32;
        let mut max_length = 0usize;
        for (length, &count) in counts.iter().enumerate().skip(1) {
            remaining <<= 1;
            remaining -= i32::from(count);
            if remaining < 0 {
                return Err(error("oversubscribed huffman table"));
            }
            if count != 0 {
                max_length = length;
            }
        }
        if remaining > 0 && (kind == TableKind::CodeLength || max_length != 1) {
            return Err(error("incomplete huffman table"));
        }

        let mut offsets = [0usize; MAX_BITS + 1];
        let mut total = 0usize;
        for length in 1..=MAX_BITS {
            offsets[length] = total;
            total += usize::from(counts[length]);
        }

        let mut symbols = vec![0u16; total];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length != 0 {
                let symbol =
                    u16::try_from(symbol).map_err(|_| error("huffman symbol out of range"))?;
                let slot = offsets[usize::from(length)];
                symbols[slot] = symbol;
                offsets[usize::from(length)] = slot + 1;
            }
        }

        Ok(Self { counts, symbols })
    }
}
