// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation background color and alpha blending tests.

use super::protocol::{has_reply, kitty, pixel, reply_text};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn composes_frames_with_background_and_alpha() {
    // Background color 0xRRGGBBAA fills pixels outside the frame rectangle.
    let mut store = GraphicsStore::new(Limits::default());
    kitty(
        &mut store,
        "a=t,f=32,s=2,v=1,i=2",
        &[9, 9, 9, 255, 9, 9, 9, 255],
        0,
        0,
    );
    let out = kitty(
        &mut store,
        "a=f,i=2,f=32,s=1,v=1,x=0,y=0,Y=287454020",
        &[255, 255, 255, 255],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    kitty(&mut store, "a=a,i=2,c=2", &[], 0, 0);
    let frame2 = store.image(2).expect("background frame").clone();
    assert_eq!(pixel(&frame2, 0, 0), [255, 255, 255, 255]);
    assert_eq!(pixel(&frame2, 1, 0), [0x11, 0x22, 0x33, 0x44]);

    // Semi-transparent source alpha blended onto a transparent background
    // preserves color and alpha.
    let mut store = GraphicsStore::new(Limits::default());
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=3", &[0, 0, 0, 255], 0, 0);
    kitty(
        &mut store,
        "a=f,i=3,f=32,s=1,v=1",
        &[200, 100, 50, 128],
        0,
        0,
    );
    kitty(&mut store, "a=a,i=3,c=2", &[], 0, 0);
    assert_eq!(pixel(store.image(3).unwrap(), 0, 0), [200, 100, 50, 128]);

    // Root frame can be edited (r=1) and invalid rectangles are rejected.
    let out = kitty(
        &mut store,
        "a=f,i=3,r=1,x=0,y=0,f=32,s=1,v=1,X=1",
        &[1, 2, 3, 4],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    kitty(&mut store, "a=a,i=3,c=1", &[], 0, 0);
    assert_eq!(pixel(store.image(3).unwrap(), 0, 0), [1, 2, 3, 4]);
    let out = kitty(
        &mut store,
        "a=f,i=3,x=1,y=0,f=32,s=1,v=1",
        &[1, 2, 3, 4],
        0,
        0,
    );
    assert!(has_reply(&out, "EINVAL"));
    assert_eq!(store.animation_frame_count(3), Some(2));
}
