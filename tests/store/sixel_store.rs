// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel store placement and pixel parity tests.

use super::protocol::{RED_SIXEL, sixel};
use corvnox_graphics::{GraphicsStore, Limits, Placement, RgbaImage, decode_sixel};

#[test]
pub(super) fn sixel_places_image_at_cursor_with_ceil_cells() {
    let mut store = GraphicsStore::new(Limits::default());
    assert_eq!(store.limits(), Limits::default());
    store.set_cell_size(4, 6);
    store.set_cell_size(0, 0); // Clamped to 1x1.

    let outcome = sixel(&mut store, RED_SIXEL, 2, 3);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.last_error().is_none());
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);
    assert_eq!(store.total_image_bytes(), 2 * 2 * 4);

    let image = store.image(1).expect("stored sixel image");
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(
        store.placements(),
        &[Placement {
            id: 1,
            image_id: 1,
            row: 2,
            col: 3,
            rows: 2,
            cols: 2,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        }]
    );

    store.set_cell_size(3, 1);
    let outcome = sixel(&mut store, RED_SIXEL, 0, 0);
    assert!(outcome.changed);
    let placement = store.placements().last().expect("second placement");
    assert_eq!((placement.id, placement.image_id), (2, 2));
    assert_eq!((placement.cols, placement.rows), (1, 2));

    let outcome = sixel(&mut store, b"not sixel", 0, 0);
    assert!(!outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.last_error().is_some());
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);
}

#[test]
pub(super) fn sixel_store_matches_decoder_pixels() {
    let mut store = GraphicsStore::new(Limits::default());
    sixel(&mut store, RED_SIXEL, 0, 0);
    let decoded = decode_sixel([0, 0, 0], RED_SIXEL, &Limits::default()).expect("decodes");
    let stored: &RgbaImage = store.image(1).expect("stored image");
    assert_eq!(stored, &decoded);
}
