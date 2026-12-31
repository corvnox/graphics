// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG tRNS transparency validation tests.

use super::checksum::stored_zlib;
use super::chunks::{chunk, ihdr_data, png_from_chunks};
use super::scanlines::filtered_scanlines;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_invalid_transparency() {
    let limits = Limits::default();
    let indexed_scan = filtered_scanlines(&[vec![0]], 1, &[]);
    let gray_scan = filtered_scanlines(&[vec![0]], 1, &[]);
    let rgb_scan = filtered_scanlines(&[vec![0, 0, 0]], 3, &[]);
    let rgba_scan = filtered_scanlines(&[vec![0, 0, 0, 0]], 4, &[]);

    // tRNS is invalid for color types that already carry alpha.
    let rgba_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 6)),
        chunk(b"tRNS", &[0, 0]),
        chunk(b"IDAT", &stored_zlib(&rgba_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&rgba_trns, &limits).expect_err("rgba trns");
    assert!(error.message().contains("alpha"));

    // tRNS with wrong length for grayscale and truecolor.
    let short_gray_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"tRNS", &[0]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&short_gray_trns, &limits).is_err());

    let short_rgb_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 2)),
        chunk(b"tRNS", &[0, 0, 0, 0]),
        chunk(b"IDAT", &stored_zlib(&rgb_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&short_rgb_trns, &limits).is_err());

    // 8-bit tRNS samples may not exceed one byte.
    let wide_gray_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"tRNS", &[0x01, 0x00]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&wide_gray_trns, &limits).expect_err("wide trns");
    assert!(error.message().contains("8-bit"));

    // Indexed tRNS must follow PLTE and match its length.
    let early_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"tRNS", &[128]),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&early_trns, &limits).is_err());

    let long_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"tRNS", &[128, 0]),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&long_trns, &limits).is_err());

    let duplicate_trns = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"tRNS", &[0, 0]),
        chunk(b"tRNS", &[0, 1]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&duplicate_trns, &limits).expect_err("duplicate trns");
    assert!(error.message().contains("tRNS"));
}
