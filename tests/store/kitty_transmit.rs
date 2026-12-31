// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty store transmit, query and placement tests.

use super::protocol::{expect_ok_reply, kitty, kitty_rgb};
use corvnox_graphics::{GraphicsStore, Limits, Placement};

#[test]
pub(super) fn kitty_transmit_place_delete_and_replies() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);

    let rgb = [1u8, 2, 3, 4, 5, 6];
    let payload = kitty_rgb("a=T,f=24,s=2,v=1,i=10,p=5,c=3,r=2,X=4,Y=5,z=-1", &rgb);
    let outcome = kitty(&mut store, &payload, 1, 2);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(10)]);
    assert!(store.last_error().is_none());
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);
    assert_eq!(store.total_image_bytes(), 2 * 4);
    assert_eq!(
        store.placements(),
        &[Placement {
            id: 5,
            image_id: 10,
            row: 1,
            col: 2,
            rows: 2,
            cols: 3,
            x_offset: 4,
            y_offset: 5,
            z: -1,
        }]
    );
    assert_eq!(
        store.image(10).expect("kitty image").pixels,
        vec![1, 2, 3, 255, 4, 5, 6, 255]
    );

    // Query produces a reply and marks the outcome changed without mutating.
    let outcome = kitty(&mut store, b"a=q,i=77", 0, 0);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(77)]);
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);

    // Place an existing image at the cursor.
    let outcome = kitty(&mut store, b"a=p,i=10,p=6,c=1,r=1,X=2,Y=3,z=7", 7, 8);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(10)]);
    assert_eq!(store.placement_count(), 2);
    assert_eq!(
        store.placements()[1],
        Placement {
            id: 6,
            image_id: 10,
            row: 7,
            col: 8,
            rows: 1,
            cols: 1,
            x_offset: 2,
            y_offset: 3,
            z: 7,
        }
    );

    // Missing c/r on a=p derive from the stored image and cell size.
    let outcome = kitty(&mut store, b"a=p,i=10,p=8", 3, 4);
    assert!(outcome.changed);
    let derived = store.placements().last().expect("derived placement");
    assert_eq!((derived.cols, derived.rows), (2, 1));
}
