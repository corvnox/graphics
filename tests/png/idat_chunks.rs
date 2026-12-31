// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG multiple IDAT chunk concatenation tests.

use super::checksum::stored_zlib;
use super::chunks::{chunk, ihdr_data, png_from_chunks};
use super::inspect::pixel;
use super::scanlines::filtered_scanlines;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn concatenates_multiple_idat_chunks() {
    let rows = vec![
        vec![1, 2, 3, 4, 5, 6, 7, 8],
        vec![9, 10, 11, 12, 13, 14, 15, 16],
    ];
    let scanlines = filtered_scanlines(&rows, 4, &[0, 3]);
    let zlib = stored_zlib(&scanlines);
    let midpoint = zlib.len() / 2;
    let png = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 2, 8, 6)),
        chunk(b"IDAT", &zlib[..midpoint]),
        chunk(b"IDAT", &[]),
        chunk(b"IDAT", &zlib[midpoint..]),
        chunk(b"IEND", &[]),
    ]);
    let image = decode_png(&png, &Limits::default()).expect("multiple idat image");

    assert_eq!((image.width, image.height), (2, 2));
    for (y, row) in rows.iter().enumerate() {
        for (x, expected) in row.as_chunks::<4>().0.iter().enumerate() {
            let actual = pixel(&image, x as u32, y as u32);
            assert_eq!(actual, *expected, "pixel ({x},{y})");
        }
    }
}
