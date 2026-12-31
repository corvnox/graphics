// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement quota eviction and replacement tests.

use super::protocol::{PIXEL_SIXEL, kitty, kitty_rgb, sixel};
use corvnox_graphics::{GraphicsStore, Limits, Placement};

#[test]
pub(super) fn placement_quota_evicts_oldest_and_replaces_same_id() {
    let limits = Limits {
        max_placements: 2,
        ..Limits::default()
    };
    let mut store = GraphicsStore::new(limits);
    for (row, col) in [(0, 0), (1, 1), (2, 2)] {
        let outcome = sixel(&mut store, PIXEL_SIXEL, row, col);
        assert!(outcome.changed);
    }
    assert_eq!(store.image_count(), 3);
    assert_eq!(store.placement_count(), 2);
    let ids: Vec<u32> = store
        .placements()
        .iter()
        .map(|placement| placement.id)
        .collect();
    assert_eq!(ids, vec![2, 3]);

    // Replacing a placement by id keeps the count and updates its fields.
    let mut unlimited = GraphicsStore::new(Limits::default());
    let rgb = [1u8, 2, 3, 4, 5, 6];
    let first = kitty_rgb("a=T,f=24,s=2,v=1,i=1,p=7,c=1,r=1", &rgb);
    kitty(&mut unlimited, &first, 0, 0);
    let second = kitty_rgb("a=T,f=24,s=2,v=1,i=2,p=7,c=2,r=3", &rgb);
    let outcome = kitty(&mut unlimited, &second, 4, 5);
    assert!(outcome.changed);
    assert_eq!(unlimited.image_count(), 2);
    assert_eq!(unlimited.placement_count(), 1);
    assert_eq!(
        unlimited.placements(),
        &[Placement {
            id: 7,
            image_id: 2,
            row: 4,
            col: 5,
            rows: 3,
            cols: 2,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        }]
    );

    // Same placement id replaced by a place action referencing another image.
    let outcome = kitty(&mut unlimited, b"a=p,i=1,p=7,c=4,r=2", 9, 8);
    assert!(outcome.changed);
    assert_eq!(unlimited.placement_count(), 1);
    let placement = unlimited.placements()[0];
    assert_eq!((placement.id, placement.image_id), (7, 1));
    assert_eq!((placement.row, placement.col), (9, 8));
    assert_eq!((placement.cols, placement.rows), (4, 2));
}
