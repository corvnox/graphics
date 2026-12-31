// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG scanline filter reconstruction tests.

use super::inspect::pixel;
use super::scanlines::filtered_scanlines;
use super::spec::PngSpec;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn applies_all_scanline_filters() {
    let rows: Vec<Vec<u8>> = (0u8..5)
        .map(|row| {
            (0u8..3)
                .flat_map(|column| {
                    let base = row.wrapping_mul(37).wrapping_add(column.wrapping_mul(53));
                    [
                        base,
                        base.wrapping_add(11),
                        base.wrapping_add(23),
                        base.wrapping_add(41),
                    ]
                })
                .collect()
        })
        .collect();
    let scanlines = filtered_scanlines(&rows, 4, &[0, 1, 2, 3, 4]);
    let png = PngSpec {
        width: 3,
        height: 5,
        bit_depth: 8,
        color_type: 6,
        palette: None,
        trns: None,
        scanlines: &scanlines,
    }
    .build();
    let image = decode_png(&png, &Limits::default()).expect("filtered image");

    assert_eq!((image.width, image.height), (3, 5));
    for (y, row) in rows.iter().enumerate() {
        for (x, expected) in row.as_chunks::<4>().0.iter().enumerate() {
            let actual = pixel(&image, x as u32, y as u32);
            assert_eq!(actual, *expected, "pixel ({x},{y})");
        }
    }
}

#[test]
pub(super) fn applies_filters_with_16_bit_pixel_stride() {
    let rows = vec![
        (0u8..24).collect::<Vec<_>>(),
        (0u8..24)
            .map(|value| value.wrapping_mul(7).wrapping_add(3))
            .collect::<Vec<_>>(),
    ];
    let scanlines = filtered_scanlines(&rows, 8, &[1, 4]);
    let png = PngSpec {
        width: 3,
        height: 2,
        bit_depth: 16,
        color_type: 6,
        palette: None,
        trns: None,
        scanlines: &scanlines,
    }
    .build();
    let image = decode_png(&png, &Limits::default()).expect("16-bit filtered image");

    assert_eq!((image.width, image.height), (3, 2));
    for (y, row) in rows.iter().enumerate() {
        for x in 0..3usize {
            let base = x * 8;
            let expected = [row[base], row[base + 2], row[base + 4], row[base + 6]];
            assert_eq!(pixel(&image, x as u32, y as u32), expected);
        }
    }
}
