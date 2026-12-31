// SPDX-License-Identifier: GPL-3.0-or-later

//! Delete selector store behavior tests.

use super::delete_fixture::delete_fixture;
use super::protocol::{kitty, kitty_raw, placement_ids};

#[test]
pub(super) fn delete_selectors_cover_cells_cursor_columns_rows_ranges_and_frames() {
    // Cell selector uses 1-based x/y per the kitty spec.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=p,x=6,y=1", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![101, 102, 103, 105]);
    let out = kitty(&mut store, "a=d,d=p,x=99,y=99", &[], 0, 0);
    assert!(!out.changed);
    assert_eq!(placement_ids(&store), vec![101, 102, 103, 105]);

    // Cursor selector uses the payload cursor cell.
    let out = kitty_raw(&mut store, b"a=d,d=c", 2, 2);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![101, 103, 105]);
    let out = kitty_raw(&mut store, b"a=d,d=c", 50, 50);
    assert!(!out.changed);

    // Cell + z selector.
    let out = kitty(&mut store, "a=d,d=q,x=1,y=1,z=5", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![103, 105]);
    let out = kitty(&mut store, "a=d,d=q,x=1,y=1,z=-1", &[], 0, 0);
    assert!(!out.changed);

    // Column selector removes placements intersecting the column.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=x,x=1", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![102, 104, 105]);

    // Row selector removes placements intersecting the row.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=y,y=1", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![102, 103, 105]);

    // Image id range selector removes images and their placements.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=r,x=2,y=4", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(placement_ids(&store), vec![101, 105]);
    assert_eq!(store.image_count(), 2);
    assert!(store.image(2).is_none());
    assert!(store.image(4).is_none());
    let out = kitty(&mut store, "a=d,d=r,x=9,y=2", &[], 0, 0);
    assert!(!out.changed);

    // Animation frame deletion keeps the root image and its placements.
    let mut store = delete_fixture();
    assert_eq!(store.animation_frame_count(5), Some(2));
    assert_eq!(store.total_animation_bytes(), 4);
    let out = kitty(&mut store, "a=d,d=f,i=5", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(store.animation_frame_count(5), Some(1));
    assert_eq!(store.total_animation_bytes(), 0);
    assert_eq!(store.current_frame_number(5), Some(1));
    assert!(store.image(5).is_some());
    assert!(placement_ids(&store).contains(&105));
    let out = kitty(&mut store, "a=d,d=f,i=5", &[], 0, 0);
    assert!(!out.changed);

    // Legacy placement-id selector and existing selectors remain intact.
    let mut store = delete_fixture();
    let out = kitty(&mut store, "a=d,d=p,p=103", &[], 0, 0);
    assert!(out.changed);
    assert!(!placement_ids(&store).contains(&103));
    let out = kitty(&mut store, "a=d,d=p,p=103", &[], 0, 0);
    assert!(!out.changed);
    let out = kitty(&mut store, "a=d,d=A", &[], 0, 0);
    assert!(out.changed);
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert!(!kitty(&mut store, "a=d,d=A", &[], 0, 0).changed);
}
