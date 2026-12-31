// SPDX-License-Identifier: GPL-3.0-or-later

//! Header, checksum, truncation and trailing-byte rejection tests.

use super::vectors::{DYNAMIC_ZLIB, FIXED_ZLIB, MULTI_ZLIB, STORED_ZLIB};
use corvnox_graphics::inflate_zlib;

#[test]
pub(super) fn rejects_bad_zlib_headers() {
    // Truncated header.
    assert!(inflate_zlib(&[], 64).is_err());
    assert!(inflate_zlib(&[0x78], 64).is_err());

    // Method 9 with a valid FCHECK so the method check is reached first.
    assert!(inflate_zlib(&[0x79, 0x18, 0x00], 64).is_err());

    // CINFO 8 (32 KiB window) with a valid FCHECK.
    assert!(inflate_zlib(&[0x88, 0x1c, 0x00], 64).is_err());

    // FCHECK does not satisfy the multiple-of-31 header rule.
    assert!(inflate_zlib(&[0x78, 0x00, 0x00], 64).is_err());

    // FDICT set with a valid FCHECK.
    assert!(inflate_zlib(&[0x78, 0xbb, 0x00], 64).is_err());
}

#[test]
pub(super) fn rejects_bad_adler32_checksum() {
    let mut corrupt = STORED_ZLIB.to_vec();
    let last = corrupt.last_mut().expect("non-empty stream");
    *last ^= 0x01;
    let error = inflate_zlib(&corrupt, 1024).expect_err("corrupt checksum");
    assert!(error.message().contains("Adler"));

    let mut zeroed = FIXED_ZLIB.to_vec();
    let checksum_start = zeroed.len() - 4;
    zeroed[checksum_start..].fill(0);
    assert!(inflate_zlib(&zeroed, 1024).is_err());
}

#[test]
pub(super) fn rejects_truncated_streams() {
    for stream in [STORED_ZLIB, FIXED_ZLIB, DYNAMIC_ZLIB, MULTI_ZLIB] {
        for cut in 0..stream.len() {
            assert!(
                inflate_zlib(&stream[..cut], 1 << 20).is_err(),
                "prefix of length {cut} must be rejected"
            );
        }
    }
}

#[test]
pub(super) fn rejects_trailing_bytes_after_stream() {
    for extra in [&[0u8][..], &[0, 0, 0, 0][..], &[0xff; 16][..]] {
        let mut with_trailing = STORED_ZLIB.to_vec();
        with_trailing.extend_from_slice(extra);
        assert!(
            inflate_zlib(&with_trailing, 1024).is_err(),
            "trailing bytes must be rejected"
        );
    }

    let mut concatenated = STORED_ZLIB.to_vec();
    concatenated.extend_from_slice(FIXED_ZLIB);
    assert!(inflate_zlib(&concatenated, 1024).is_err());
}
