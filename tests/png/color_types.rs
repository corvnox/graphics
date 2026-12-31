// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG 8-bit color type decoding tests.

use super::checksum::stored_zlib;
use super::chunks::{chunk, ihdr_data, png_from_chunks};
use super::inspect::pixel;
use super::scanlines::filtered_scanlines;
use super::spec::plain_png;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn decodes_grayscale_8_bit_with_trns() {
    let rows = vec![vec![10, 127, 255]];
    let png = plain_png(3, 1, 8, 0, None, Some(&[0x00, 0x7F]), &rows);
    let image = decode_png(&png, &Limits::default()).expect("grayscale image");

    assert_eq!((image.width, image.height), (3, 1));
    assert_eq!(image.pixels.len(), 12);
    assert_eq!(pixel(&image, 0, 0), [10, 10, 10, 255]);
    assert_eq!(pixel(&image, 1, 0), [127, 127, 127, 0]);
    assert_eq!(pixel(&image, 2, 0), [255, 255, 255, 255]);
}

#[test]
pub(super) fn decodes_rgb_8_bit_with_trns() {
    let rows = vec![vec![1, 2, 3, 4, 5, 6], vec![255, 0, 0, 0, 255, 0]];
    let trns = [0x00, 0x01, 0x00, 0x02, 0x00, 0x03];
    let png = plain_png(2, 2, 8, 2, None, Some(&trns), &rows);
    let image = decode_png(&png, &Limits::default()).expect("rgb image");

    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(pixel(&image, 0, 0), [1, 2, 3, 0]);
    assert_eq!(pixel(&image, 1, 0), [4, 5, 6, 255]);
    assert_eq!(pixel(&image, 0, 1), [255, 0, 0, 255]);
    assert_eq!(pixel(&image, 1, 1), [0, 255, 0, 255]);
}

#[test]
pub(super) fn decodes_palette_with_trns_and_ignores_ancillary_chunks() {
    let palette = [255, 0, 0, 0, 255, 0, 0, 0, 255];
    let trns = [128, 0];
    let rows = vec![vec![0, 1], vec![2, 0]];
    let scanlines = filtered_scanlines(&rows, 1, &[]);
    let png = png_from_chunks(&[
        chunk(b"IHDR", &ihdr_data(2, 2, 8, 3)),
        chunk(b"tEXt", b"comment\0ignored before image data"),
        chunk(b"PLTE", &palette),
        chunk(b"tRNS", &trns),
        chunk(b"IDAT", &stored_zlib(&scanlines)),
        chunk(b"tEXt", b"comment\0ignored after image data"),
        chunk(b"IEND", &[]),
    ]);
    let image = decode_png(&png, &Limits::default()).expect("palette image");

    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(pixel(&image, 0, 0), [255, 0, 0, 128]);
    assert_eq!(pixel(&image, 1, 0), [0, 255, 0, 0]);
    assert_eq!(pixel(&image, 0, 1), [0, 0, 255, 255]);
    assert_eq!(pixel(&image, 1, 1), [255, 0, 0, 128]);
}

#[test]
pub(super) fn decodes_gray_alpha_8_bit() {
    let rows = vec![vec![10, 255, 200, 0]];
    let png = plain_png(2, 1, 8, 4, None, None, &rows);
    let image = decode_png(&png, &Limits::default()).expect("gray alpha image");

    assert_eq!((image.width, image.height), (2, 1));
    assert_eq!(pixel(&image, 0, 0), [10, 10, 10, 255]);
    assert_eq!(pixel(&image, 1, 0), [200, 200, 200, 0]);
}

#[test]
pub(super) fn decodes_rgba_8_bit() {
    let rows = vec![vec![1, 2, 3, 4, 5, 6, 7, 8]];
    let png = plain_png(2, 1, 8, 6, None, None, &rows);
    let image = decode_png(&png, &Limits::default()).expect("rgba image");

    assert_eq!((image.width, image.height), (2, 1));
    assert_eq!(pixel(&image, 0, 0), [1, 2, 3, 4]);
    assert_eq!(pixel(&image, 1, 0), [5, 6, 7, 8]);
}
