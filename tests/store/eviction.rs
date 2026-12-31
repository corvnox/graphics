// SPDX-License-Identifier: GPL-3.0-or-later

//! Image LRU eviction tests.

use super::protocol::{PIXEL_SIXEL, kitty, kitty_rgb, sixel};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn image_lru_eviction_removes_placements() {
    let limits = Limits {
        max_images: 2,
        ..Limits::default()
    };
    let mut store = GraphicsStore::new(limits);
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    sixel(&mut store, PIXEL_SIXEL, 1, 1);
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);

    // Reading image 1 makes image 2 the least-recently-used entry.
    assert!(store.image(1).is_some());
    let outcome = sixel(&mut store, PIXEL_SIXEL, 2, 2);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 2);
    assert!(store.image(1).is_some());
    assert!(store.image(2).is_none());
    assert!(store.image(3).is_some());
    assert_eq!(store.placement_count(), 2);
    assert!(
        store
            .placements()
            .iter()
            .all(|placement| placement.image_id != 2)
    );
    assert_eq!(store.total_image_bytes(), 2 * 4);

    // A kitty place action also counts as a use of the image.
    let mut store = GraphicsStore::new(Limits {
        max_images: 2,
        ..Limits::default()
    });
    let rgb = [1u8, 2, 3];
    kitty(&mut store, &kitty_rgb("a=t,f=24,s=1,v=1,i=10", &rgb), 0, 0);
    kitty(&mut store, &kitty_rgb("a=t,f=24,s=1,v=1,i=20", &rgb), 0, 0);
    let outcome = kitty(&mut store, b"a=p,i=10,p=1", 0, 0);
    assert!(outcome.changed);
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    assert!(store.image(10).is_some());
    assert!(store.image(20).is_none());
    assert_eq!(store.image_count(), 2);
}
