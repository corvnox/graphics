// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded, strict zlib (RFC 1950) and DEFLATE (RFC 1951) decompression.

use alloc::vec;
use alloc::vec::Vec;

use crate::error::GraphicsError;

/// Maximum Huffman code length supported by DEFLATE.
const MAX_BITS: usize = 15;

/// Base lengths for literal/length symbols 257 through 285.
const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];

/// Extra bits encoded after each length symbol.
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];

/// Base distances for distance symbols 0 through 29.
const DISTANCE_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];

/// Extra bits encoded after each distance symbol.
const DISTANCE_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

/// Order in which code-length alphabet code lengths appear in a dynamic block.
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

/// Builds a [`GraphicsError`] with a static message.
fn error(message: &'static str) -> GraphicsError {
    GraphicsError::new(message)
}

/// LSB-first bit reader over a byte slice.
struct BitReader<'a> {
    data: &'a [u8],
    bit_pos: usize,
}

impl<'a> BitReader<'a> {
    /// Creates a reader positioned at the first bit of `data`.
    fn new(data: &'a [u8]) -> Self {
        Self { data, bit_pos: 0 }
    }

    /// Reads a single bit, returning zero or one.
    fn read_bit(&mut self) -> Result<u32, GraphicsError> {
        let byte_index = self.bit_pos >> 3;
        let bit_index = self.bit_pos & 7;
        let Some(&byte) = self.data.get(byte_index) else {
            return Err(error("deflate stream is truncated"));
        };
        self.bit_pos += 1;
        Ok(u32::from((byte >> bit_index) & 1))
    }

    /// Reads `count` bits in LSB-first order.
    fn read_bits(&mut self, count: u32) -> Result<u32, GraphicsError> {
        let mut value = 0u32;
        for shift in 0..count {
            value |= self.read_bit()? << shift;
        }
        Ok(value)
    }

    /// Discards bits up to the next byte boundary.
    fn align_to_byte(&mut self) {
        self.bit_pos = (self.bit_pos + 7) & !7;
    }

    /// Reads one byte at a byte-aligned position.
    fn read_aligned_byte(&mut self) -> Result<u8, GraphicsError> {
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
    fn remaining_bytes(&self) -> Result<usize, GraphicsError> {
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

/// Incremental Adler-32 checksum calculator.
struct Adler32 {
    low: u32,
    high: u32,
}

impl Adler32 {
    /// Creates the checksum state for an empty message.
    fn new() -> Self {
        Self { low: 1, high: 0 }
    }

    /// Adds one byte to the checksum.
    fn update(&mut self, byte: u8) {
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
    fn finish(&self) -> u32 {
        (self.high << 16) | self.low
    }
}

/// Role of a Huffman table, used to apply the relevant completeness rule.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TableKind {
    /// Code-length alphabet for dynamic block headers.
    CodeLength,
    /// Literal/length alphabet for DEFLATE symbols.
    LiteralLength,
    /// Distance alphabet for backreferences.
    Distance,
}

/// Canonical Huffman decoding table.
struct Huffman {
    /// Number of symbols for each code length, indexed by length.
    counts: [u16; MAX_BITS + 1],
    /// Symbols ordered by canonical code (length, then symbol value).
    symbols: Vec<u16>,
}

impl Huffman {
    /// Validates `lengths` and builds a canonical decoding table.
    fn build(lengths: &[u8], kind: TableKind) -> Result<Self, GraphicsError> {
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

    /// Decodes one symbol from the bitstream.
    fn decode(&self, reader: &mut BitReader<'_>) -> Result<u16, GraphicsError> {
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

/// Builds the fixed literal/length and distance Huffman tables.
fn fixed_tables() -> Result<(Huffman, Huffman), GraphicsError> {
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
fn read_dynamic_tables(reader: &mut BitReader<'_>) -> Result<(Huffman, Huffman), GraphicsError> {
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

/// Appends one byte to the output and updates the checksum and limit.
fn push_byte(
    output: &mut Vec<u8>,
    adler: &mut Adler32,
    byte: u8,
    max_output: usize,
) -> Result<(), GraphicsError> {
    if output.len() >= max_output {
        return Err(error("zlib output exceeds limit"));
    }
    output.push(byte);
    adler.update(byte);
    Ok(())
}

/// Copies a bounded, overlapping backreference from earlier output.
fn copy_backreference(
    output: &mut Vec<u8>,
    adler: &mut Adler32,
    distance: usize,
    length: usize,
    max_output: usize,
) -> Result<(), GraphicsError> {
    if distance == 0 || distance > output.len() {
        return Err(error("backreference distance exceeds produced output"));
    }
    let Some(room) = max_output.checked_sub(output.len()) else {
        return Err(error("zlib output exceeds limit"));
    };
    if length > room {
        return Err(error("zlib output exceeds limit"));
    }
    for _ in 0..length {
        let byte = output[output.len() - distance];
        output.push(byte);
        adler.update(byte);
    }
    Ok(())
}

/// Decodes a stored (uncompressed) DEFLATE block.
fn inflate_stored_block(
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
fn inflate_huffman_block(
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
    let Some(&cmf) = input.first() else {
        return Err(error("zlib stream is truncated"));
    };
    let Some(&flg) = input.get(1) else {
        return Err(error("zlib stream is truncated"));
    };

    if cmf & 0x0F != 8 {
        return Err(error("unsupported zlib compression method"));
    }
    if cmf >> 4 > 7 {
        return Err(error("invalid zlib window size"));
    }
    if ((u16::from(cmf) << 8) | u16::from(flg)) % 31 != 0 {
        return Err(error("invalid zlib header check"));
    }
    if flg & 0x20 != 0 {
        return Err(error("zlib preset dictionary is not supported"));
    }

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
    let expected_adler = match reader.remaining_bytes()? {
        4 => {
            let mut bytes = [0u8; 4];
            for byte in &mut bytes {
                *byte = reader.read_aligned_byte()?;
            }
            u32::from_be_bytes(bytes)
        }
        0..=3 => return Err(error("zlib stream is missing Adler-32 checksum")),
        _ => return Err(error("trailing data after zlib stream")),
    };

    if adler.finish() != expected_adler {
        return Err(error("zlib Adler-32 checksum mismatch"));
    }

    Ok(output)
}
