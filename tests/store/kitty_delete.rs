// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty store delete action tests.

use super::protocol::{kitty, kitty_rgb};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn kitty_delete_and_replies() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let rgb = [1u8, 2, 3, 4, 5, 6];
    let payload = kitty_rgb("a=T,f=24,s=2,v=1,i=10,p=5,c=3,r=2,X=4,Y=5,z=-1", &rgb);
    kitty(&mut store, &payload, 1, 2);
    kitty(&mut store, b"a=p,i=10,p=6,c=1,r=1,X=2,Y=3,z=7", 7, 8);
    kitty(&mut store, b"a=p,i=10,p=8", 3, 4);

    // Delete one placement.
    let outcome = kitty(&mut store, b"a=d,d=p,p=6", 0, 0);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert_eq!(store.placement_count(), 2);
    assert!(store.placements().iter().all(|placement| placement.id != 6));

    // Delete placements only keeps images.
    let outcome = kitty(&mut store, b"a=d,d=a", 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 0);

    // A repeated no-op delete reports no change.
    let outcome = kitty(&mut store, b"a=d,d=a", 0, 0);
    assert!(!outcome.changed);

    // Delete an image and all of its placements.
    kitty(&mut store, b"a=p,i=10,p=9", 0, 0);
    assert_eq!(store.placement_count(), 1);
    let outcome = kitty(&mut store, b"a=d,d=i,i=10", 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert_eq!(store.total_image_bytes(), 0);
    assert!(store.image(10).is_none());

    // Auto identifiers for both image and placement start from 1.
    let payload = kitty_rgb("a=T,f=24,s=1,v=1", &[9, 8, 7]);
    let outcome = kitty(&mut store, &payload, 0, 0);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.image(1).is_some());
    assert_eq!(
        (store.placements()[0].id, store.placements()[0].image_id),
        (1, 1)
    );

    // Delete-all removes images and placements.
    let outcome = kitty(&mut store, b"a=d,d=A", 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);

    // Invalid image data yields a protocol error reply and captures the error.
    let payload = kitty_rgb("a=T,f=24,s=1,v=1,i=99", &[1, 2, 3]);
    let mut broken = payload;
    let len = broken.len();
    broken[len - 4..].fill(b'!');
    let outcome = kitty(&mut store, &broken, 0, 0);
    assert!(outcome.changed);
    assert_eq!(outcome.replies.len(), 1);
    assert!(store.last_error().is_some());
    assert!(store.image(99).is_none());

    // Placing a missing image is rejected with an error reply.
    let outcome = kitty(&mut store, b"a=p,i=999,p=1", 0, 0);
    assert_eq!(outcome.replies.len(), 1);
    assert!(store.last_error().is_some());
    assert_eq!(store.placement_count(), 0);
}
