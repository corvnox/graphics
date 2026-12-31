// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG palette validation tests.

use super::checksum::stored_zlib;
use super::chunks::{chunk, ihdr_data, png_from_chunks};
use super::scanlines::filtered_scanlines;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_invalid_palette() {
    let limits = Limits::default();
    let indexed_scan = filtered_scanlines(&[vec![0]], 1, &[]);
    let gray_scan = filtered_scanlines(&[vec![0]], 1, &[]);

    // Missing PLTE for color type 3.
    let missing_plte = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&missing_plte, &limits).is_err());

    // Palette index outside the table.
    let out_of_range = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"PLTE", &[10, 20, 30]),
        chunk(
            b"IDAT",
            &stored_zlib(&filtered_scanlines(&[vec![1]], 1, &[])),
        ),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&out_of_range, &limits).expect_err("palette index");
    assert!(error.message().contains("palette index"));

    // Invalid PLTE lengths: empty, non-multiple of 3, more than 256 entries.
    for palette in [Vec::<u8>::new(), vec![1u8, 2], vec![0u8; 771]] {
        let png = png_from_chunks(&[
            chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
            chunk(b"PLTE", &palette),
            chunk(b"IDAT", &stored_zlib(&indexed_scan)),
            chunk(b"IEND", &[]),
        ]);
        let error = decode_png(&png, &limits).expect_err("invalid palette length");
        assert!(error.message().contains("PLTE"));
    }

    // PLTE is invalid for grayscale color types.
    let gray_palette = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 0)),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"IDAT", &stored_zlib(&gray_scan)),
        chunk(b"IEND", &[]),
    ]);
    let error = decode_png(&gray_palette, &limits).expect_err("gray palette");
    assert!(error.message().contains("grayscale"));

    // PLTE must precede IDAT.
    let late_palette = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(1, 1, 8, 3)),
        chunk(b"IDAT", &stored_zlib(&indexed_scan)),
        chunk(b"PLTE", &[1, 2, 3]),
        chunk(b"IEND", &[]),
    ]);
    assert!(decode_png(&late_palette, &limits).is_err());
}
