// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic animation tick and frame selection tests.

use super::protocol::{kitty, pixel, reply_text, solid_rgba};
use corvnox_graphics::{AnimationState, GraphicsStore, Limits};

#[test]
pub(super) fn ticks_frames_deterministically_and_exposes_image_frame() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(1, 1);
    let red = solid_rgba(2, 2, [200, 0, 0, 255]);
    let green = solid_rgba(2, 2, [0, 200, 0, 255]);
    let blue = solid_rgba(2, 2, [0, 0, 200, 255]);

    let out = kitty(&mut store, "a=t,f=32,s=2,v=2,i=1", &red, 0, 0);
    assert!(out.changed);
    assert!(store.last_error().is_none());
    let out = kitty(&mut store, "a=f,i=1,f=32,s=2,v=2,z=100", &green, 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let out = kitty(&mut store, "a=f,i=1,f=32,s=2,v=2,z=50", &blue, 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));

    assert_eq!(store.animation_frame_count(1), Some(3));
    assert_eq!(store.current_frame_number(1), Some(1));
    assert_eq!(store.animation_state(1), Some(AnimationState::Stopped));
    assert_eq!(store.total_frame_count(), 3);
    assert_eq!(store.total_image_bytes(), 3 * 16);
    assert_eq!(store.total_animation_bytes(), 2 * 16);
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [200, 0, 0, 255]);

    // Set the root frame gap and start looping playback (s=3).
    let out = kitty(&mut store, "a=a,i=1,r=1,z=100", &[], 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));
    let out = kitty(&mut store, "a=a,i=1,s=3", &[], 0, 0);
    assert!(reply_text(&out.replies[0]).contains("OK"));
    assert_eq!(store.animation_state(1), Some(AnimationState::Running));

    // Frame 1 (red) holds for 100ms.
    assert!(!store.tick_ms(0));
    assert!(!store.tick_ms(50));
    assert!(!store.tick_ms(49));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [200, 0, 0, 255]);
    assert!(store.tick_ms(1));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [0, 200, 0, 255]);

    // Frame 2 (green) holds for 100ms, then frame 3 (blue) for 50ms.
    assert!(store.tick_ms(100));
    assert_eq!(store.current_frame_number(1), Some(3));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [0, 0, 200, 255]);
    assert!(store.tick_ms(50));
    assert_eq!(store.current_frame_number(1), Some(1));
    assert_eq!(pixel(store.image(1).unwrap(), 0, 0), [200, 0, 0, 255]);

    // advance_animation is an alias for tick_ms.
    assert!(!store.advance_animation(10));
    assert_eq!(store.current_frame_number(1), Some(1));

    // Stateless time-based selection cycles gaps from frame 1 at t=0.
    assert_eq!(
        pixel(store.image_frame(1, 0).unwrap(), 0, 0),
        [200, 0, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 99).unwrap(), 0, 0),
        [200, 0, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 100).unwrap(), 0, 0),
        [0, 200, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 199).unwrap(), 0, 0),
        [0, 200, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 200).unwrap(), 0, 0),
        [0, 0, 200, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 250).unwrap(), 0, 0),
        [200, 0, 0, 255]
    );
    assert_eq!(
        pixel(store.image_frame(1, 350).unwrap(), 0, 0),
        [0, 200, 0, 255]
    );
    assert!(store.image_frame(999, 0).is_none());
}
