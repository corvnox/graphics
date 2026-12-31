// SPDX-License-Identifier: GPL-3.0-or-later

//! Store clear and scroll tests.

use super::base64::encode_base64;
use super::png_builder::sample_png;
use super::protocol::{PIXEL_SIXEL, RED_SIXEL, iterm2, kitty, kitty_rgb, sixel};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn clear_resets_images_placements_and_pending_state() {
    let mut store = GraphicsStore::new(Limits::default());
    sixel(&mut store, RED_SIXEL, 1, 1);
    let metadata = kitty_rgb("a=T,f=24,s=1,v=1,i=3,p=4", &[1, 2, 3]);
    kitty(&mut store, &metadata, 2, 2);
    let b64 = encode_base64(&sample_png());
    let part = format!("FilePart=:{}", &b64[..b64.len() / 2]);
    iterm2(&mut store, part.as_bytes(), 0, 0);
    sixel(&mut store, b"bad ", 0, 0);
    assert!(store.last_error().is_some());

    store.clear();
    assert_eq!(store.image_count(), 0);
    assert_eq!(store.placement_count(), 0);
    assert_eq!(store.total_image_bytes(), 0);
    assert!(store.placements().is_empty());
    assert!(store.image(1).is_none());
    assert!(store.last_error().is_none());

    // Pending chunked iTerm2 state is gone after clear.
    let outcome = iterm2(&mut store, b"FileEnd", 0, 0);
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());

    // Automatic identifiers restart from 1 after clear.
    sixel(&mut store, PIXEL_SIXEL, 0, 0);
    assert!(store.image(1).is_some());
    assert_eq!(
        (store.placements()[0].id, store.placements()[0].image_id),
        (1, 1)
    );
}

#[test]
pub(super) fn scroll_shifts_placements_and_reports_changes() {
    let mut store = GraphicsStore::new(Limits::default());
    let payload = kitty_rgb("a=T,f=24,s=1,v=1,i=1", &[1, 2, 3]);
    let outcome = kitty(&mut store, &payload, 3, 2);
    assert!(outcome.changed);
    assert_eq!(store.placements()[0].row, 3);
    assert!(!store.scroll(0));
    assert!(store.scroll(-2));
    assert_eq!(store.placements()[0].row, 1);
    assert!(store.scroll(1));
    assert_eq!(store.placements()[0].row, 2);
}
