// SPDX-License-Identifier: GPL-3.0-or-later

//! Stored and Huffman DEFLATE block decoding.

use alloc::vec::Vec;

use super::adler::Adler32;
use super::bits::BitReader;
use super::constants::{DISTANCE_BASE, DISTANCE_EXTRA, LENGTH_BASE, LENGTH_EXTRA};
use super::error::error;
use super::huffman::Huffman;
use super::output::{copy_backreference, push_byte};
use crate::error::GraphicsError;

/// Decodes a stored (uncompressed) DEFLATE block.
pub(super) fn inflate_stored_block(
    reader: &mut BitReader<'_>,
    output: &mut Vec<u8>,
    adler: &mut Adler32,
    max_output: usize,
) -> Result<(), GraphicsError> {
    reader.align_to_byte();
    let length = u16::from_le_bytes([reader.read_aligned_byte()?, reader.read_aligned_byte()?]);
    let complement = u16::from_le_bytes([reader.read_aligned_byte()?, reader.read_aligned_byte()?]);
    if length != !complement {
        return Err(error("stored block length check failed"));
    }

    let length = usize::from(length);
    let Some(room) = max_output.checked_sub(output.len()) else {
        return Err(error("zlib output exceeds limit"));
    };
    if length > room {
        return Err(error("zlib output exceeds limit"));
    }
    for _ in 0..length {
        let byte = reader.read_aligned_byte()?;
        output.push(byte);
        adler.update(byte);
    }
    Ok(())
}

/// Decodes symbols until the end-of-block symbol using the given Huffman tables.
pub(super) fn inflate_huffman_block(
    reader: &mut BitReader<'_>,
    literal_length: &Huffman,
    distance: &Huffman,
    output: &mut Vec<u8>,
    adler: &mut Adler32,
    max_output: usize,
) -> Result<(), GraphicsError> {
    loop {
        let symbol = literal_length.decode(reader)?;
        match symbol {
            0..=255 => push_byte(output, adler, symbol as u8, max_output)?,
            256 => return Ok(()),
            257..=285 => {
                let code = usize::from(symbol - 257);
                let extra = reader.read_bits(u32::from(LENGTH_EXTRA[code]))? as usize;
                let length = usize::from(LENGTH_BASE[code]) + extra;
                let distance_symbol = distance.decode(reader)?;
                if distance_symbol > 29 {
                    return Err(error("invalid distance code"));
                }
                let distance_code = usize::from(distance_symbol);
                let extra = reader.read_bits(u32::from(DISTANCE_EXTRA[distance_code]))? as usize;
                let distance = usize::from(DISTANCE_BASE[distance_code]) + extra;
                copy_backreference(output, adler, distance, length, max_output)?;
            }
            _ => return Err(error("invalid literal/length code")),
        }
    }
}
