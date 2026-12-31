// SPDX-License-Identifier: GPL-3.0-or-later

//! Hostile stored and fixed DEFLATE block tests.

use super::bitwriter::{BitWriter, zlib_stream};
use super::encoding::{adler32, start_fixed_block, write_fixed_symbol};
use corvnox_graphics::inflate_zlib;

#[test]
pub(super) fn rejects_hostile_deflate_streams() {
    // Invalid block type 3.
    let mut writer = BitWriter::new();
    writer.write_bits(1, 1);
    writer.write_bits(3, 2);
    assert!(inflate_zlib(&zlib_stream(writer, 0), 1024).is_err());

    // Stored block with LEN/NLEN mismatch.
    let mut writer = BitWriter::new();
    writer.write_bits(1, 1);
    writer.write_bits(0, 2);
    writer.write_aligned_bytes(&[0x01, 0x00, 0x00, 0x00]);
    writer.write_aligned_bytes(b"a");
    assert!(inflate_zlib(&zlib_stream(writer, adler32(b"a")), 1024).is_err());

    // Stored block whose declared length exceeds the available input.
    let truncated_stored = [0x78, 0x01, 0x01, 0x05, 0x00, 0xfa, 0xff, b'a', b'b'];
    let error = inflate_zlib(&truncated_stored, 1024).expect_err("truncated stored block");
    assert!(error.message().contains("truncated"));

    // Fixed block using reserved literal/length symbol 286.
    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, 286);
    write_fixed_symbol(&mut writer, 256);
    assert!(inflate_zlib(&zlib_stream(writer, adler32(&[])), 1024).is_err());

    // Fixed block using reserved distance code 30.
    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, u16::from(b'a'));
    write_fixed_symbol(&mut writer, 257);
    writer.write_code(30, 5);
    write_fixed_symbol(&mut writer, 256);
    assert!(inflate_zlib(&zlib_stream(writer, adler32(b"aaaa")), 1024).is_err());
}
