// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame compose and editing tests.

use super::protocol::{has_reply, kitty, pixel, reply_text, solid_rgba};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn composes_and_edits_frames() {
    let mut store = GraphicsStore::new(Limits::default());
    let red = solid_rgba(4, 4, [100, 0, 0, 255]);
    let blue = solid_rgba(4, 4, [0, 0, 255, 255]);
    kitty(&mut store, "a=t,f=32,s=4,v=4,i=1", &red, 0, 0);
    kitty(&mut store, "a=f,i=1,f=32,s=4,v=4,z=10", &blue, 0, 0);

    // Compose 2x2 from root (1) at (1,1) onto frame 2 at (2,2), overwrite.
    let out = kitty(
        &mut store,
        "a=c,i=1,r=1,c=2,w=2,h=2,X=1,Y=1,x=2,y=2,C=1",
        &[],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    kitty(&mut store, "a=a,i=1,c=2", &[], 0, 0);
    let frame2 = store.image(1).expect("frame 2").clone();
    assert_eq!(pixel(&frame2, 0, 0), [0, 0, 255, 255]);
    assert_eq!(pixel(&frame2, 2, 2), [100, 0, 0, 255]);
    assert_eq!(pixel(&frame2, 3, 3), [100, 0, 0, 255]);
    assert_eq!(pixel(&frame2, 1, 1), [0, 0, 255, 255]);

    // Edit frame 2 rectangle with an opaque white pixel (overwrite).
    let out = kitty(
        &mut store,
        "a=f,i=1,r=2,x=0,y=0,f=32,s=1,v=1,X=1",
        &[255, 255, 255, 255],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let frame2 = store.image(1).expect("frame 2").clone();
    assert_eq!(pixel(&frame2, 0, 0), [255, 255, 255, 255]);

    // Same-frame overlapping compose is rejected with EINVAL.
    let out = kitty(
        &mut store,
        "a=c,i=1,r=2,c=2,w=2,h=2,X=0,Y=0,x=1,y=1",
        &[],
        0,
        0,
    );
    assert!(has_reply(&out, "EINVAL"));
    assert!(store.last_error().is_some());

    // Out-of-bounds compose and missing frames are rejected.
    let out = kitty(
        &mut store,
        "a=c,i=1,r=1,c=2,w=4,h=4,X=1,Y=1,x=0,y=0",
        &[],
        0,
        0,
    );
    assert!(has_reply(&out, "EINVAL"));
    let out = kitty(&mut store, "a=c,i=1,r=9,c=2", &[], 0, 0);
    assert!(has_reply(&out, "ENOENT"));
    let out = kitty(&mut store, "a=f,i=404,f=32,s=1,v=1", &[1, 2, 3, 4], 0, 0);
    assert!(has_reply(&out, "ENOENT"));
}
