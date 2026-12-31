// SPDX-License-Identifier: GPL-3.0-or-later

//! Mutated PNG byte resilience tests.

use super::spec::plain_png;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn survives_mutated_png_bytes() {
    let rows = vec![
        vec![10, 20, 30, 255, 40, 50, 60, 128],
        vec![70, 80, 90, 0, 100, 110, 120, 200],
    ];
    let png = plain_png(2, 2, 8, 6, None, None, &rows);
    let limits = Limits::default();
    let mut state = 0x9E37_79B9_7F4A_7C15u64;

    for _ in 0..2048 {
        let mut mutated = png.clone();
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let index =
            usize::try_from((state >> 33) % u64::try_from(mutated.len()).expect("png length"))
                .expect("index fits usize");
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        mutated[index] ^= 1u8 << ((state >> 61) as u32);

        if let Ok(image) = decode_png(&mutated, &limits) {
            assert_eq!((image.width, image.height), (2, 2));
            assert_eq!(image.pixels.len(), 16);
        }
    }
}
