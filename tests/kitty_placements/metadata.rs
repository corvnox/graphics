// SPDX-License-Identifier: GPL-3.0-or-later

//! Placeholder cursor policy and source metadata storage tests.

use super::encoding::rgba;
use super::protocol::{has_reply, kitty};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn placeholder_cursor_policy_and_source_metadata_are_stored() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let out = kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=20,p=30,c=3,r=2,U=1,C=1,x=2,y=3,w=10,h=20,X=4,Y=5",
        &rgba(10, 20, 30, 255),
        1,
        2,
    );
    assert!(has_reply(&out, "OK"));
    let placement = store.placements()[0];
    assert_eq!(
        (
            placement.id,
            placement.image_id,
            placement.row,
            placement.col
        ),
        (30, 20, 1, 2)
    );
    assert_eq!((placement.cols, placement.rows), (3, 2));
    assert_eq!((placement.x_offset, placement.y_offset), (4, 5));
    let meta = store.placement_meta(30).expect("placeholder metadata");
    assert!(meta.unicode_placeholder);
    assert!(meta.no_cursor_move);
    assert_eq!(meta.parent, None);
    assert_eq!((meta.source_x, meta.source_y), (2, 3));
    assert_eq!((meta.source_width, meta.source_height), (10, 20));

    // Plain placements store default metadata.
    let out = kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=21,p=31,c=1,r=1",
        &rgba(1, 1, 1, 255),
        0,
        0,
    );
    assert!(has_reply(&out, "OK"));
    assert_eq!(store.placement_meta(31), Some(Default::default()));

    // clear drops placement metadata as well.
    store.clear();
    assert!(store.placement_meta(30).is_none());
}
