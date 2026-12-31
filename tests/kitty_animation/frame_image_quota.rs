// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation image-byte and total-frame quota tests.

use super::protocol::{has_reply, kitty};
use corvnox_graphics::{AnimationLimits, GraphicsStore, Limits};

#[test]
pub(super) fn frame_image_quota_bounds() {
    // Image-byte quota and total-frame quota reject additional frames.
    let mut byte_limited = GraphicsStore::new(Limits {
        max_image_bytes: 6,
        ..Limits::default()
    });
    kitty(
        &mut byte_limited,
        "a=t,f=32,s=1,v=1,i=1",
        &[0, 0, 0, 255],
        0,
        0,
    );
    let out = kitty(
        &mut byte_limited,
        "a=f,i=1,f=32,s=1,v=1,z=1",
        &[1, 0, 0, 255],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(byte_limited.total_image_bytes(), 4);
    assert_eq!(byte_limited.total_frame_count(), 1);

    let mut total_limited = GraphicsStore::new(Limits::default());
    total_limited.set_animation_limits(AnimationLimits {
        max_total_frames: 1,
        ..AnimationLimits::default()
    });
    kitty(
        &mut total_limited,
        "a=t,f=32,s=1,v=1,i=1",
        &[0, 0, 0, 255],
        0,
        0,
    );
    let out = kitty(
        &mut total_limited,
        "a=f,i=1,f=32,s=1,v=1,z=1",
        &[1, 0, 0, 255],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(total_limited.animation_frame_count(1), Some(1));
}
