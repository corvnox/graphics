// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel background and transparency tests.

use super::fixtures::{BLUE, RED, TRANSPARENT, pixel};
use corvnox_graphics::{Limits, decode_sixel};

#[test]
pub(super) fn p2_selects_transparent_or_register_zero_background() {
    let limits = Limits::default();
    let payload = b"\"1;1;2;2#0;2;0;0;100#1;2;100;0;0@";

    let transparent = decode_sixel([0, 1, 0], payload, &limits).expect("transparent sixel");
    assert_eq!(transparent.width, 2);
    assert_eq!(transparent.height, 2);
    assert_eq!(pixel(&transparent, 0, 0), RED);
    assert_eq!(pixel(&transparent, 1, 0), TRANSPARENT);
    assert_eq!(pixel(&transparent, 0, 1), TRANSPARENT);
    assert_eq!(pixel(&transparent, 1, 1), TRANSPARENT);

    for p2 in [0, 2] {
        let opaque = decode_sixel([0, p2, 0], payload, &limits).expect("opaque sixel");
        assert_eq!(pixel(&opaque, 0, 0), RED);
        assert_eq!(pixel(&opaque, 1, 0), BLUE);
        assert_eq!(pixel(&opaque, 0, 1), BLUE);
        assert_eq!(pixel(&opaque, 1, 1), BLUE);
    }
}
