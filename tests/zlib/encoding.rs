// SPDX-License-Identifier: GPL-3.0-or-later

//! Adler-32 and fixed/dynamic block builders for test streams.

use super::bitwriter::BitWriter;
use super::vectors::CODE_LENGTH_ORDER;

pub(super) fn adler32(data: &[u8]) -> u32 {
    let mut low = 1u32;
    let mut high = 0u32;
    for &byte in data {
        low = (low + u32::from(byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    (high << 16) | low
}

pub(super) fn write_fixed_symbol(writer: &mut BitWriter, symbol: u16) {
    match symbol {
        0..=143 => writer.write_code(0x30 + u32::from(symbol), 8),
        144..=255 => writer.write_code(0x190 + u32::from(symbol - 144), 9),
        256..=279 => writer.write_code(u32::from(symbol - 256), 7),
        280..=287 => writer.write_code(0xC0 + u32::from(symbol - 280), 8),
        _ => panic!("symbol {symbol} is not part of the fixed alphabet"),
    }
}

pub(super) fn start_fixed_block(writer: &mut BitWriter) {
    writer.write_bits(1, 1);
    writer.write_bits(1, 2);
}

pub(super) fn start_dynamic_block(
    writer: &mut BitWriter,
    literal_count: usize,
    distance_count: usize,
    code_lengths: &[u8; 19],
    code_length_count: usize,
) {
    writer.write_bits(1, 1);
    writer.write_bits(2, 2);
    writer.write_bits(
        u32::try_from(literal_count - 257).expect("literal header"),
        5,
    );
    writer.write_bits(
        u32::try_from(distance_count - 1).expect("distance header"),
        5,
    );
    writer.write_bits(
        u32::try_from(code_length_count - 4).expect("code length header"),
        4,
    );
    for &symbol in &CODE_LENGTH_ORDER[..code_length_count] {
        writer.write_bits(u32::from(code_lengths[symbol]), 3);
    }
}
