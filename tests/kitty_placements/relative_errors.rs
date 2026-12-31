// SPDX-License-Identifier: GPL-3.0-or-later

//! Relative placement parent, cycle and depth error tests.

use super::encoding::rgba;
use super::protocol::{has_reply, kitty, placement_ids};
use corvnox_graphics::{AnimationLimits, GraphicsStore, Limits};

#[test]
pub(super) fn relative_placement_errors_parent_cycle_and_depth() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    kitty(
        &mut store,
        "a=T,f=32,s=1,v=1,i=10,p=5,c=1,r=1",
        &rgba(1, 2, 3, 255),
        1,
        1,
    );
    let out = kitty(&mut store, "a=p,i=10,p=6,P=10,Q=5,H=1", &[], 0, 0);
    assert!(has_reply(&out, "OK"));
    assert_eq!(placement_ids(&store), vec![5, 6]);

    // Missing or partial parents are rejected with ENOPARENT.
    for control in [
        "a=p,i=10,p=20,P=10,Q=999",
        "a=p,i=10,p=21,P=10",
        "a=p,i=10,p=22,Q=5",
    ] {
        let out = kitty(&mut store, control, &[], 0, 0);
        assert!(has_reply(&out, "ENOPARENT"), "control {control}");
        assert!(store.last_error().is_some());
    }
    assert_eq!(placement_ids(&store), vec![5, 6]);

    // Replacing a placement so it becomes a descendant of itself is a cycle.
    let out = kitty(&mut store, "a=p,i=10,p=5,P=10,Q=6", &[], 0, 0);
    assert!(has_reply(&out, "ECYCLE"));
    assert_eq!(placement_ids(&store), vec![5, 6]);
    let parent = store
        .placements()
        .iter()
        .find(|p| p.id == 5)
        .copied()
        .unwrap();
    assert_eq!((parent.row, parent.col), (1, 1));

    // Chain depth limit reports ETOODEEP.
    store.set_animation_limits(AnimationLimits {
        max_relative_depth: 2,
        ..AnimationLimits::default()
    });
    let out = kitty(&mut store, "a=p,i=10,p=7,P=10,Q=6,V=1", &[], 0, 0);
    assert!(has_reply(&out, "OK"));
    let out = kitty(&mut store, "a=p,i=10,p=8,P=10,Q=7,V=1", &[], 0, 0);
    assert!(has_reply(&out, "ETOODEEP"));
    assert_eq!(placement_ids(&store), vec![5, 6, 7]);

    // Relative placement never uses the cursor coordinates.
    let child = store
        .placements()
        .iter()
        .find(|p| p.id == 7)
        .copied()
        .unwrap();
    assert_eq!((child.row, child.col), (2, 2));
}
