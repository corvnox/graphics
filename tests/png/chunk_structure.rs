// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG chunk ordering and critical chunk tests.

use super::checksum::stored_zlib;
use super::chunks::{chunk, ihdr_data, png_from_chunks};
use super::scanlines::filtered_scanlines;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_invalid_chunk_structure() {
    let limits = Limits::default();

    let rows = vec![vec![1, 2, 3, 4]];
    let scanlines = filtered_scanlines(&rows, 4, &[]);
    let unknown_critical = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"ABCD", &[1, 2, 3]),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&unknown_critical, &limits).expect_err("unknown critical");
    assert!(
        error.message().contains("critical"),
        "unexpected message: {}",
        error.message()
    );

    let invalid_type = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"Ab1D", &[]),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&invalid_type, &limits).is_err());

    let ancillary_first = png_from_chunks(&[
        chunk(b"tEXt", b"key\0value"),
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&ancillary_first, &limits).is_err());

    let duplicate_ihdr = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&duplicate_ihdr, &limits).is_err());
}
