// SPDX-License-Identifier: GPL-3.0-or-later

//! Fixed and dynamic DEFLATE Huffman table construction.

use alloc::vec;

use super::bits::BitReader;
use super::constants::CODE_LENGTH_ORDER;
use super::error::error;
use super::huffman::{Huffman, TableKind};
use crate::error::GraphicsError;

/// Builds the fixed literal/length and distance Huffman tables.
pub(super) fn fixed_tables() -> Result<(Huffman, Huffman), GraphicsError> {
    let mut literal_lengths = [0u8; 288];
    literal_lengths[0..=143].fill(8);
    literal_lengths[144..=255].fill(9);
    literal_lengths[256..=279].fill(7);
    literal_lengths[280..=287].fill(8);
    let literal_length = Huffman::build(&literal_lengths, TableKind::LiteralLength)?;
    let distance = Huffman::build(&[5u8; 32], TableKind::Distance)?;
    Ok((literal_length, distance))
}

/// Reads the dynamic block header and returns its literal/length and distance tables.
pub(super) fn read_dynamic_tables(
    reader: &mut BitReader<'_>,
) -> Result<(Huffman, Huffman), GraphicsError> {
    let literal_count = reader.read_bits(5)? as usize + 257;
    let distance_count = reader.read_bits(5)? as usize + 1;
    if literal_count > 286 {
        return Err(error("too many literal/length codes"));
    }

    let code_length_count = reader.read_bits(4)? as usize + 4;
    let mut code_lengths = [0u8; 19];
    for &symbol in &CODE_LENGTH_ORDER[..code_length_count] {
        code_lengths[symbol] = reader.read_bits(3)? as u8;
    }
    let code_length_table = Huffman::build(&code_lengths, TableKind::CodeLength)?;

    let total_lengths = literal_count + distance_count;
    let mut lengths = vec![0u8; total_lengths];
    let mut index = 0usize;
    while index < total_lengths {
        let symbol = code_length_table.decode(reader)?;
        match symbol {
            0..=15 => {
                lengths[index] = symbol as u8;
                index += 1;
            }
            16 => {
                if index == 0 {
                    return Err(error("code length repeat without previous length"));
                }
                let previous = lengths[index - 1];
                let repeat = reader.read_bits(2)? as usize + 3;
                if repeat > total_lengths - index {
                    return Err(error("code length repeat exceeds table"));
                }
                lengths[index..index + repeat].fill(previous);
                index += repeat;
            }
            17 => {
                let repeat = reader.read_bits(3)? as usize + 3;
                if repeat > total_lengths - index {
                    return Err(error("code length repeat exceeds table"));
                }
                index += repeat;
            }
            18 => {
                let repeat = reader.read_bits(7)? as usize + 11;
                if repeat > total_lengths - index {
                    return Err(error("code length repeat exceeds table"));
                }
                index += repeat;
            }
            _ => return Err(error("invalid code length symbol")),
        }
    }

    if lengths[256] == 0 {
        return Err(error("missing end-of-block code"));
    }

    let literal_length = Huffman::build(&lengths[..literal_count], TableKind::LiteralLength)?;
    let distance = Huffman::build(&lengths[literal_count..], TableKind::Distance)?;
    Ok((literal_length, distance))
}
