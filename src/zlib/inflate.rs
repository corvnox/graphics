// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded zlib-wrapped DEFLATE decompression entry point.

use alloc::vec::Vec;

use super::adler::Adler32;
use super::bits::BitReader;
use super::blocks::{inflate_huffman_block, inflate_stored_block};
use super::error::error;
use super::header;
use super::tables::{fixed_tables, read_dynamic_tables};
use super::trailer;
use crate::error::GraphicsError;

/// Inflates a zlib-wrapped DEFLATE stream with a hard output ceiling.
///
/// The decoder validates the RFC 1950 header (compression method, window size,
/// header check bits and the preset-dictionary flag), decodes stored, fixed
/// Huffman and dynamic Huffman DEFLATE blocks, enforces bounded backreferences,
/// rejects trailing data and verifies the Adler-32 checksum.
///
/// # Errors
///
/// Returns [`GraphicsError`] when the stream is malformed, truncated, has a bad
/// header or checksum, contains an invalid Huffman table or backreference, has
/// trailing bytes, or would produce more than `max_output` bytes.
pub fn inflate_zlib(input: &[u8], max_output: usize) -> Result<Vec<u8>, GraphicsError> {
    header::validate(input)?;

    let mut reader = BitReader::new(&input[2..]);
    let mut output = Vec::new();
    let mut adler = Adler32::new();
    let mut fixed = None;

    loop {
        let final_block = reader.read_bit()? != 0;
        let block_type = reader.read_bits(2)?;
        match block_type {
            0 => inflate_stored_block(&mut reader, &mut output, &mut adler, max_output)?,
            1 => {
                if fixed.is_none() {
                    fixed = Some(fixed_tables()?);
                }
                let (literal_length, distance) = fixed
                    .as_ref()
                    .ok_or_else(|| error("fixed huffman tables unavailable"))?;
                inflate_huffman_block(
                    &mut reader,
                    literal_length,
                    distance,
                    &mut output,
                    &mut adler,
                    max_output,
                )?;
            }
            2 => {
                let (literal_length, distance) = read_dynamic_tables(&mut reader)?;
                inflate_huffman_block(
                    &mut reader,
                    &literal_length,
                    &distance,
                    &mut output,
                    &mut adler,
                    max_output,
                )?;
            }
            _ => return Err(error("invalid deflate block type")),
        }

        if final_block {
            break;
        }
    }

    reader.align_to_byte();
    trailer::verify(&mut reader, &adler)?;
    Ok(output)
}
