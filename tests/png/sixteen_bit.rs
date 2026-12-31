// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG 16-bit color type decoding tests.

use super::inspect::pixel;
use super::spec::plain_png;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn decodes_16_bit_color_types() {
    let rgba = vec![vec![
        0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0, 0xFF, 0xFF, 0x80, 0x00, 0x7F, 0xFF, 0x00,
        0x01,
    ]];
    let png = plain_png(2, 1, 16, 6, None, None, &rgba);
    let image = decode_png(&png, &Limits::default()).expect("rgba16 image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x56, 0x9A, 0xDE]);
    assert_eq!(pixel(&image, 1, 0), [0xFF, 0x80, 0x7F, 0x00]);

    // Exact 16-bit tRNS comparison must distinguish the low byte.
    let gray = vec![vec![0x12, 0x34, 0x12, 0x35]];
    let png = plain_png(2, 1, 16, 0, None, Some(&[0x12, 0x34]), &gray);
    let image = decode_png(&png, &Limits::default()).expect("gray16 trns image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x12, 0x12, 0]);
    assert_eq!(pixel(&image, 1, 0), [0x12, 0x12, 0x12, 255]);

    let rgb = vec![vec![0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC]];
    let trns = [0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC];
    let png = plain_png(1, 1, 16, 2, None, Some(&trns), &rgb);
    let image = decode_png(&png, &Limits::default()).expect("rgb16 trns image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x56, 0x9A, 0]);

    let gray_alpha = vec![vec![0x12, 0x34, 0xAB, 0xCD]];
    let png = plain_png(1, 1, 16, 4, None, None, &gray_alpha);
    let image = decode_png(&png, &Limits::default()).expect("gray alpha16 image");
    assert_eq!(pixel(&image, 0, 0), [0x12, 0x12, 0x12, 0xAB]);
}
