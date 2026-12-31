// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG truncation and trailing data tests.

use super::checksum::{SIGNATURE, stored_zlib};
use super::chunks::{chunk, ihdr_data, png_from_chunks};
use super::scanlines::filtered_scanlines;
use super::spec::plain_png;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_truncated_and_trailing_data() {
    let rows = vec![vec![1, 2, 3, 4, 5, 6, 7, 8]];
    let png = plain_png(2, 1, 8, 6, None, None, &rows);
    assert!(decode_png(&png, &Limits::default()).is_ok());

    for cut in 0..png.len() {
        let error = decode_png(&png[..cut], &Limits::default()).expect_err("truncated prefix");
        assert!(!error.message().is_empty());
    }

    let mut extended = png.clone();
    extended.push(0);
    let error = decode_png(&extended, &Limits::default()).expect_err("trailing byte");
    assert!(error.message().contains("trailing"));

    let mut bad_signature = png.clone();
    bad_signature[0] ^= 0xFF;
    assert!(decode_png(&bad_signature, &Limits::default()).is_err());
    assert!(decode_png(&[], &Limits::default()).is_err());
    assert!(decode_png(&SIGNATURE, &Limits::default()).is_err());

    let scanlines = filtered_scanlines(&rows, 4, &[]);
    let no_iend = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
    ]);
    assert!(decode_png(&no_iend, &Limits::default()).is_err());

    let non_empty_iend = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[0]),
    ]);
    assert!(decode_png(&non_empty_iend, &Limits::default()).is_err());

    let no_idat = png_from_chunks(&[chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)), chunk(b"IEND", &[])]);
    assert!(decode_png(&no_idat, &Limits::default()).is_err());

    let mut huge_length = SIGNATURE.to_vec();
    huge_length.extend_from_slice(&chunk(b"IHDR", &ihdr_data(2, 1, 8, 6)));
    huge_length.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, b'I', b'D', b'A', b'T']);
    let error = decode_png(&huge_length, &Limits::default()).expect_err("huge chunk length");
    assert!(
        error.message().contains("truncated"),
        "unexpected message: {}",
        error.message()
    );
}
