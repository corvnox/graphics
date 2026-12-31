// SPDX-License-Identifier: GPL-3.0-or-later

//! Image byte quota and replacement accounting tests.

use super::protocol::{PIXEL_SIXEL, kitty, kitty_rgb, sixel};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn bytes_quota_evicts_lru_and_replacement_adjusts_bytes() {
    let limits = Limits {
        max_image_bytes: 8,
        ..Limits::default()
    };
    let mut store = GraphicsStore::new(limits);
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    sixel(&mut store, PIXEL_SIXEL, 1, 1);
    assert_eq!(store.total_image_bytes(), 8);
    assert!(store.image(1).is_some());
    sixel(&mut store, PIXEL_SIXEL, 2, 2);
    assert_eq!(store.total_image_bytes(), 8);
    assert!(store.image(1).is_some());
    assert!(store.image(2).is_none());
    assert!(store.image(3).is_some());
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);

    // Replacing the same image id replaces its bytes instead of adding them.
    let mut store = GraphicsStore::new(Limits {
        max_image_bytes: 64,
        ..Limits::default()
    });
    let one_pixel = [1u8, 2, 3, 4];
    let two_pixels = [1u8, 2, 3, 4, 5, 6, 7, 8];
    kitty(
        &mut store,
        &kitty_rgb("a=t,f=32,s=1,v=1,i=5", &one_pixel),
        0,
        0,
    );
    kitty(
        &mut store,
        &kitty_rgb("a=t,f=32,s=1,v=1,i=6", &one_pixel),
        0,
        0,
    );
    assert_eq!(store.total_image_bytes(), 8);
    kitty(
        &mut store,
        &kitty_rgb("a=t,f=32,s=2,v=1,i=5", &two_pixels),
        0,
        0,
    );
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.total_image_bytes(), 12);
    assert_eq!(
        store.image(5).expect("replacement image").pixels,
        two_pixels
    );

    // An image larger than the byte limit is rejected.
    let mut tiny = GraphicsStore::new(Limits {
        max_image_bytes: 3,
        ..Limits::default()
    });
    let outcome = sixel(&mut tiny, PIXEL_SIXEL, 0, 0);
    assert!(!outcome.changed);
    assert!(tiny.last_error().is_some());
    assert_eq!(tiny.image_count(), 0);
    assert_eq!(tiny.total_image_bytes(), 0);
}
