// SPDX-License-Identifier: GPL-3.0-or-later

//! Relative placement scroll and cascade tests.

use super::protocol::{has_reply, kitty};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn relative_placements_follow_parents_scroll_and_cascade() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let pixel = [1, 2, 3, 255];
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=10,p=5,c=2,r=2",
        &pixel,
        2,
        3,
    );
    let out = kitty(&mut store, "a=p,i=10,p=6,P=10,Q=5,H=2,V=1", &[], 0, 0);
    assert!(has_reply(&out, "OK"));
    assert_eq!(store.image_count(), 1);
    let placements = store.placements();
    assert_eq!(placements.len(), 2);
    let parent = placements.iter().find(|p| p.id == 5).unwrap();
    assert_eq!((parent.row, parent.col), (2, 3));
    let child = placements.iter().find(|p| p.id == 6).unwrap();
    assert_eq!((child.row, child.col), (3, 5));
    let meta = store.placement_meta(6).expect("child metadata");
    assert_eq!(meta.parent, Some((10, 5)));
    assert_eq!((meta.h_offset, meta.v_offset), (2, 1));

    // Create image 11 and make a grandchild placement relative to id 6.
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=11", &[4, 5, 6, 255], 0, 0);
    let out = kitty(&mut store, "a=p,i=11,p=7,P=10,Q=6,H=-1,V=2", &[], 9, 9);
    assert!(has_reply(&out, "OK"));
    let grandchild = store
        .placements()
        .iter()
        .find(|p| p.id == 7)
        .copied()
        .expect("grandchild");
    assert_eq!(
        (grandchild.image_id, grandchild.row, grandchild.col),
        (11, 5, 4)
    );
    assert_eq!(store.placement_meta(7).unwrap().parent, Some((10, 6)));

    // Scrolling shifts parents and children together.
    assert!(store.scroll(-1));
    let row_of = |store: &GraphicsStore, id: u32| {
        store
            .placements()
            .iter()
            .find(|p| p.id == id)
            .map(|p| (p.row, p.col))
            .unwrap()
    };
    assert_eq!(row_of(&store, 5), (1, 3));
    assert_eq!(row_of(&store, 6), (2, 5));
    assert_eq!(row_of(&store, 7), (4, 4));

    // Deleting the parent cascades through children and metadata.
    let out = kitty(&mut store, "a=d,d=p,p=5", &[], 0, 0);
    assert!(out.changed);
    assert!(store.placements().is_empty());
    assert!(store.placement_meta(5).is_none());
    assert!(store.placement_meta(6).is_none());
    assert!(store.placement_meta(7).is_none());
    assert_eq!(store.image_count(), 2);
}
