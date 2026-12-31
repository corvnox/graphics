// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation duration and frame gap quota tests.

use super::protocol::{has_reply, kitty, reply_text};
use corvnox_graphics::{AnimationLimits, GraphicsStore, Limits};

#[test]
pub(super) fn frame_timing_quota_bounds() {
    // Duration and gap quotas apply to controls and new frames.
    let mut timed = GraphicsStore::new(Limits::default());
    timed.set_animation_limits(AnimationLimits {
        max_frames: 16,
        max_total_frames: 16,
        max_animation_bytes: 4096,
        max_duration_ms: 100,
        max_frame_gap_ms: 80,
        max_relative_depth: 4,
    });
    kitty(&mut timed, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    let out = kitty(
        &mut timed,
        "a=f,i=1,f=32,s=1,v=1,z=60",
        &[1, 0, 0, 255],
        0,
        0,
    );
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let out = kitty(&mut timed, "a=a,i=1,r=1,z=50", &[], 0, 0);
    assert!(has_reply(&out, "ENOSPC"));
    let out = kitty(&mut timed, "a=a,i=1,r=1,z=100", &[], 0, 0);
    assert!(has_reply(&out, "ENOSPC"));
    let out = kitty(
        &mut timed,
        "a=f,i=1,f=32,s=1,v=1,z=50",
        &[2, 0, 0, 255],
        0,
        0,
    );
    assert!(has_reply(&out, "ENOSPC"));
    let out = kitty(&mut timed, "a=a,i=1,s=9", &[], 0, 0);
    assert!(has_reply(&out, "EINVAL"));
    let out = kitty(&mut timed, "a=a,i=1,c=99", &[], 0, 0);
    assert!(has_reply(&out, "ENOENT"));

    // Default gap exceeding a tiny per-frame gap limit is rejected.
    let mut tiny_gap = GraphicsStore::new(Limits::default());
    tiny_gap.set_animation_limits(AnimationLimits {
        max_frame_gap_ms: 10,
        ..AnimationLimits::default()
    });
    kitty(&mut tiny_gap, "a=t,f=32,s=1,v=1,i=1", &[0, 0, 0, 255], 0, 0);
    let out = kitty(&mut tiny_gap, "a=f,i=1,f=32,s=1,v=1", &[1, 0, 0, 255], 0, 0);
    assert!(has_reply(&out, "ENOSPC"));
    assert_eq!(tiny_gap.animation_frame_count(1), Some(1));
}
