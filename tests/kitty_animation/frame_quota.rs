// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame count and byte flood quota tests.

use super::protocol::{has_reply, kitty, reply_text};
use corvnox_graphics::{AnimationLimits, GraphicsStore, Limits};

#[test]
pub(super) fn frame_quota_bounds() {
    // Per-image frame quota plus total-frame, animation-byte and image-byte
    // quotas reject frame floods without leaking accounting.
    let mut limited = GraphicsStore::new(Limits {
        max_image_bytes: 32,
        ..Limits::default()
    });
    limited.set_animation_limits(AnimationLimits {
        max_frames: 4,
        max_total_frames: 4,
        max_animation_bytes: 12,
        max_duration_ms: 1000,
        max_frame_gap_ms: 500,
        max_relative_depth: 4,
    });
    kitty(&mut limited, "a=t,f=32,s=1,v=1,i=1", &[1, 1, 1, 1], 0, 0);
    assert_eq!(limited.total_frame_count(), 1);
    for expected in 2..=4 {
        let out = kitty(
            &mut limited,
            "a=f,i=1,f=32,s=1,v=1,z=10",
            &[expected, 0, 0, 255],
            0,
            0,
        );
        assert!(reply_text(&out.replies[0]).contains("OK"));
        assert_eq!(limited.animation_frame_count(1), Some(expected as usize));
    }
    // Frame count quota (max_frames=4 including root).
    let out = kitty(
        &mut limited,
        "a=f,i=1,f=32,s=1,v=1,z=10",
        &[9, 9, 9, 9],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(limited.animation_frame_count(1), Some(4));
    assert_eq!(limited.total_frame_count(), 4);
    assert_eq!(limited.total_animation_bytes(), 12);

    // Frame flood loop stays bounded and never panics.
    let mut flood = GraphicsStore::new(Limits::default());
    flood.set_animation_limits(AnimationLimits {
        max_frames: 8,
        ..AnimationLimits::default()
    });
    kitty(&mut flood, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    let mut rejected = 0usize;
    for index in 0..200u32 {
        let out = kitty(
            &mut flood,
            "a=f,i=1,f=32,s=1,v=1,z=10",
            &[index as u8, 1, 2, 3],
            0,
            0,
        );
        if has_reply(&out, "ENOSPC") {
            rejected += 1;
        }
    }
    assert_eq!(flood.animation_frame_count(1), Some(8));
    assert_eq!(rejected, 200 - 7);
    assert!(flood.total_image_bytes() <= Limits::default().max_image_bytes);
}
