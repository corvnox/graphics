// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG invalid IDAT stream tests.

use super::checksum::stored_zlib;
use super::chunks::{chunk, ihdr_data, png_from_chunks};
use super::scanlines::filtered_scanlines;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_invalid_idat_streams() {
    let limits = Limits::default();
    let rows = vec![vec![1, 2, 3, 4]];
    let scanlines = filtered_scanlines(&rows, 4, &[]);
    let zlib = stored_zlib(&scanlines);

    let separated = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &zlib[..1]),
        chunk(b"tEXt", b"separator\0x"),
        chunk(b"IDAT", &zlib[1..]),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&separated, &limits).expect_err("non-consecutive idat");
    assert!(error.message().contains("consecutive"));

    let not_zlib = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", b"not zlib"),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&not_zlib, &limits).is_err());

    let empty_idat = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &[]),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&empty_idat, &limits).is_err());

    for data in [vec![0u8, 0, 0, 0], vec![0u8, 0, 0, 0, 0, 0]] {
        let mismatch = png_from_chunks(&[
            chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
            chunk(b"IDAT", &stored_zlib(&data)),
            chunk(b"IEND", &[]),
        ]);
        assert!(
            decode_png(&mismatch, &limits).is_err(),
            "scanline length {} must fail",
            data.len()
        );
    }

    let bad_filter = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&[5, 0, 0, 0, 0])),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&bad_filter, &limits).expect_err("bad filter");
    assert!(
        error.message().contains("filter"),
        "unexpected message: {}",
        error.message()
    );

    // Inflated data larger than the declared image must be rejected by the cap.
    let bomb = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"IDAT", &stored_zlib(&[0u8; 64])),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&bomb, &limits).is_err());
}
