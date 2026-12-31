// SPDX-License-Identifier: GPL-3.0-or-later

//! Zero quota and limit rejection tests.

use super::base64::encode_base64;
use super::png_builder::sample_png;
use super::protocol::{RED_SIXEL, iterm2, kitty, kitty_rgb, sixel};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn zero_limits_reject_payloads() {
    let zero = Limits {
        max_image_bytes: 0,
        max_dimension: 0,
        max_images: 0,
        max_placements: 0,
        max_payload_bytes: 0,
    };
    let mut store = GraphicsStore::new(zero);
    let outcome = sixel(&mut store, RED_SIXEL, 0, 0);
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());
    let outcome = iterm2(
        &mut store,
        format!("File=:{}", encode_base64(&sample_png())).as_bytes(),
        0,
        0,
    );
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());
    let payload = kitty_rgb("a=T,f=24,s=1,v=1,i=1", &[1, 2, 3]);
    let outcome = kitty(&mut store, &payload, 0, 0);
    assert_eq!(outcome.replies.len(), 1);
    assert!(store.last_error().is_some());
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert_eq!(store.total_image_bytes(), 0);
}
