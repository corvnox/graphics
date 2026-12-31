// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel raster and cursor control tests.

use super::fixtures::{BLACK, GREEN, RED, pixel};
use corvnox_graphics::{Limits, decode_sixel};

#[test]
pub(super) fn raster_attributes_set_canvas_and_clip_drawing() {
    let limits = Limits::default();

    let payload = b"\"1;1;5;12#1;2;100;0;0@";
    let image = decode_sixel([0, 0, 0], payload, &limits).expect("raster canvas");
    assert_eq!(image.width, 5);
    assert_eq!(image.height, 12);
    assert_eq!(pixel(&image, 0, 0), RED);
    assert_eq!(pixel(&image, 1, 0), BLACK);
    assert_eq!(pixel(&image, 0, 1), BLACK);
    assert_eq!(pixel(&image, 4, 11), BLACK);

    // Drawing beyond the declared raster is clipped to the raster size.
    let clipped =
        decode_sixel([0, 0, 0], b"\"1;1;2;2#1;2;100;0;0!10~", &limits).expect("clipped canvas");
    assert_eq!(clipped.width, 2);
    assert_eq!(clipped.height, 2);
    for y in 0..2 {
        for x in 0..2 {
            assert_eq!(pixel(&clipped, x, y), RED);
        }
    }
}

#[test]
pub(super) fn carriage_return_rewinds_and_line_feed_advances_band() {
    let limits = Limits::default();

    let cr = decode_sixel([0, 0, 0], b"\"1;1;2;1#1;2;100;0;0@@$#2;2;0;100;0@", &limits)
        .expect("carriage return");
    assert_eq!(cr.width, 2);
    assert_eq!(cr.height, 1);
    assert_eq!(pixel(&cr, 0, 0), GREEN);
    assert_eq!(pixel(&cr, 1, 0), RED);

    let lf = decode_sixel([0, 0, 0], b"\"1;1;1;12#1;2;100;0;0~-#2;2;0;100;0@", &limits)
        .expect("line feed");
    assert_eq!(lf.width, 1);
    assert_eq!(lf.height, 12);
    for y in 0..6 {
        assert_eq!(pixel(&lf, 0, y), RED);
    }
    assert_eq!(pixel(&lf, 0, 6), GREEN);
    for y in 7..12 {
        assert_eq!(pixel(&lf, 0, y), BLACK);
    }
}
