// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG invalid header field tests.

use super::checksum::stored_zlib;
use super::chunks::{chunk, ihdr_data_with, png_from_chunks};
use super::spec::minimal_png;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_invalid_headers() {
    let limits = Limits::default();

    for (depth, color_type) in [
        (4u8, 0u8),
        (8, 1),
        (8, 5),
        (8, 7),
        (16, 3),
        (1, 0),
        (8, 9),
        (16, 9),
    ] {
        let png = minimal_png(1, 1, depth, color_type);
        assert!(
            decode_png(&png, &limits).is_err(),
            "depth {depth} color type {color_type} must fail"
        );
    }

    assert!(decode_png(&minimal_png(0, 1, 8, 6), &limits).is_err());
    assert!(decode_png(&minimal_png(1, 0, 8, 6), &limits).is_err());
    assert!(decode_png(&minimal_png(u32::MAX, u32::MAX, 8, 6), &limits).is_err());

    let too_big = minimal_png(8192, 8192, 8, 6);
    let error = decode_png(&too_big, &limits).expect_err("byte quota");
    assert!(error.message().contains("bytes"));

    let compression = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data_with(1, 1, 8, 6, 1, 0, 0)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&compression, &limits).is_err());

    let filter_method = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data_with(1, 1, 8, 6, 0, 1, 0)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&filter_method, &limits).is_err());

    let interlaced = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data_with(1, 1, 8, 6, 0, 0, 1)),
        chunk(b"IDAT", &stored_zlib(&[])),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&interlaced, &limits).expect_err("interlaced");
    assert!(
        error.message().contains("interlacing"),
        "unexpected message: {}",
        error.message()
    );
}
