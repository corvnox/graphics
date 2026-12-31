// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation loading, finite-loop and stop playback tests.

use super::protocol::{kitty, solid_rgba};
use corvnox_graphics::{AnimationState, GraphicsStore, Limits};

#[test]
pub(super) fn loading_mode_finite_loops_and_stop() {
    let mut store = GraphicsStore::new(Limits::default());
    let red = solid_rgba(1, 1, [255, 0, 0, 255]);
    let green = solid_rgba(1, 1, [0, 255, 0, 255]);
    let blue = solid_rgba(1, 1, [0, 0, 255, 255]);
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=1", &red, 0, 0);
    kitty(&mut store, "a=a,i=1,r=1,z=30", &[], 0, 0);
    kitty(&mut store, "a=f,i=1,f=32,s=1,v=1,z=30", &green, 0, 0);
    kitty(&mut store, "a=a,i=1,s=2", &[], 0, 0);
    assert_eq!(store.animation_state(1), Some(AnimationState::Loading));

    assert!(store.tick_ms(30));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert!(!store.tick_ms(60));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert_eq!(store.animation_state(1), Some(AnimationState::Loading));

    // New frames arrive and playback continues in loading mode.
    kitty(&mut store, "a=f,i=1,f=32,s=1,v=1,z=30", &blue, 0, 0);
    assert!(store.tick_ms(30));
    assert_eq!(store.current_frame_number(1), Some(3));
    assert!(!store.tick_ms(30));
    assert_eq!(store.current_frame_number(1), Some(3));

    // Finite loops: v=2 means loop once (two full passes), then stop.
    let mut store = GraphicsStore::new(Limits::default());
    kitty(&mut store, "a=t,f=32,s=1,v=1,i=1", &red, 0, 0);
    kitty(&mut store, "a=a,i=1,r=1,z=10", &[], 0, 0);
    kitty(&mut store, "a=f,i=1,f=32,s=1,v=1,z=10", &green, 0, 0);
    kitty(&mut store, "a=a,i=1,s=3,v=2", &[], 0, 0);
    assert!(store.tick_ms(10));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert!(store.tick_ms(10));
    assert_eq!(store.current_frame_number(1), Some(1));
    assert!(store.tick_ms(10));
    assert_eq!(store.current_frame_number(1), Some(2));
    assert!(!store.tick_ms(10));
    assert_eq!(store.animation_state(1), Some(AnimationState::Stopped));
    assert_eq!(store.current_frame_number(1), Some(2));

    // Stopping resets playback; generic tick does nothing.
    kitty(&mut store, "a=a,i=1,c=1", &[], 0, 0);
    assert_eq!(store.current_frame_number(1), Some(1));
    kitty(&mut store, "a=a,i=1,s=1", &[], 0, 0);
    assert_eq!(store.animation_state(1), Some(AnimationState::Stopped));
    assert!(!store.tick_ms(1000));
    assert_eq!(store.current_frame_number(1), Some(1));
}
