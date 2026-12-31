// SPDX-License-Identifier: GPL-3.0-or-later

//! Hostile dynamic Huffman and backreference tests.

use super::bitwriter::{BitWriter, zlib_stream};
use super::encoding::{adler32, start_dynamic_block, start_fixed_block, write_fixed_symbol};
use corvnox_graphics::inflate_zlib;

#[test]
pub(super) fn rejects_hostile_dynamic_huffman_streams() {
    // Backreference reaching before the start of the produced output.
    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, u16::from(b'a'));
    write_fixed_symbol(&mut writer, 257);
    writer.write_code(1, 5); // Distance code 1, base distance 2.
    write_fixed_symbol(&mut writer, 256);
    assert!(inflate_zlib(&zlib_stream(writer, adler32(b"aaaa")), 1024).is_err());

    // Dynamic block whose literal/length table is oversubscribed.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[1] = 1;
    code_lengths[18] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    for _ in 0..258 {
        writer.write_code(0, 1); // Symbol 1 repeated 258 times.
    }
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Dynamic block starting with a repeat-previous-length symbol.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[1] = 1;
    code_lengths[16] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    writer.write_code(1, 1); // Symbol 16.
    writer.write_bits(0, 2);
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Dynamic block where a repeat overflows the declared length table.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[1] = 1;
    code_lengths[18] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    writer.write_code(1, 1); // Symbol 18.
    writer.write_bits(127, 7); // Repeat 138 zeroes.
    writer.write_code(1, 1); // Symbol 18 again.
    writer.write_bits(127, 7); // Exceeds 258 entries.
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Dynamic block whose literal/length table lacks the end-of-block symbol.
    let mut writer = BitWriter::new();
    let mut code_lengths = [0u8; 19];
    code_lengths[0] = 1;
    code_lengths[1] = 1;
    start_dynamic_block(&mut writer, 257, 1, &code_lengths, 18);
    for _ in 0..258 {
        writer.write_code(0, 1); // Symbol 0 sets every length to zero.
    }
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());
}
