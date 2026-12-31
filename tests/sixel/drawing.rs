// SPDX-License-Identifier: GPL-3.0-or-later

//! Basic sixel color and glyph drawing tests.

use super::fixtures::{BLACK, GREEN, RED, pixel};
use corvnox_graphics::{Limits, decode_sixel};

#[test]
pub(super) fn draws_basic_sixel_with_opaque_background() {
    let limits = Limits::default();
    let payload = b"\"1;1;2;2#1;2;100;0;0@@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("basic image");

    assert_eq!(image.width, 2);
    assert_eq!(image.height, 2);
    assert_eq!(image.pixels.len(), 16);
    assert_eq!(pixel(&image, 0, 0), RED);
    assert_eq!(pixel(&image, 1, 0), RED);
    assert_eq!(pixel(&image, 0, 1), BLACK);
    assert_eq!(pixel(&image, 1, 1), BLACK);
}

#[test]
pub(super) fn defines_selects_and_scales_color_registers() {
    let limits = Limits::default();
    let payload = b"\"1;1;4;1#1;2;100;0;0#2;2;0;100;0#3;2;0;50;100#1@#2@#3@#2@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("colored image");

    assert_eq!(image.width, 4);
    assert_eq!(image.height, 1);
    assert_eq!(pixel(&image, 0, 0), RED);
    assert_eq!(pixel(&image, 1, 0), GREEN);
    assert_eq!(pixel(&image, 2, 0), [0, 128, 255, 255]);
    assert_eq!(pixel(&image, 3, 0), GREEN);
}

#[test]
pub(super) fn repeats_glyphs_across_columns() {
    let limits = Limits::default();
    let payload = b"\"1;1;4;1#1;2;100;0;0!4@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("repeated image");

    assert_eq!(image.width, 4);
    assert_eq!(image.height, 1);
    for x in 0..4 {
        assert_eq!(pixel(&image, x, 0), RED);
    }
}
