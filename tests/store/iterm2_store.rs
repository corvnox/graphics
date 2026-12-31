// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 store display and placement tests.

use super::base64::encode_base64;
use super::png_builder::sample_png;
use super::protocol::iterm2;
use corvnox_graphics::{GraphicsStore, Limits, Placement};

#[test]
pub(super) fn iterm2_displays_png_and_places_it_at_cursor() {
    let mut store = GraphicsStore::new(Limits::default());
    let b64 = encode_base64(&sample_png());
    let payload = format!("File=width=10;height=5:{b64}");
    let outcome = iterm2(&mut store, payload.as_bytes(), 4, 5);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    assert!(store.last_error().is_none());
    assert_eq!(store.image_count(), 1);
    assert_eq!(store.placement_count(), 1);
    assert_eq!(store.total_image_bytes(), 2 * 2 * 4);
    assert_eq!(
        store.placements(),
        &[Placement {
            id: 1,
            image_id: 1,
            row: 4,
            col: 5,
            rows: 5,
            cols: 10,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        }]
    );

    // Without explicit dimensions, cols/rows are ceil(image / cell).
    store.set_cell_size(1, 2);
    let outcome = iterm2(&mut store, format!("File=:{b64}").as_bytes(), 1, 1);
    assert!(outcome.changed);
    let placement = store.placements().last().expect("second placement");
    assert_eq!((placement.id, placement.image_id), (2, 2));
    assert_eq!((placement.cols, placement.rows), (2, 1));

    // Download-only and malformed payloads do not change the scene.
    let outcome = iterm2(&mut store, format!("File=inline=0:{b64}").as_bytes(), 0, 0);
    assert!(!outcome.changed);
    assert_eq!(store.image_count(), 2);
    let outcome = iterm2(&mut store, b"File=:!!!!", 0, 0);
    assert!(!outcome.changed);
    assert!(store.last_error().is_some());
    assert_eq!(store.image_count(), 2);
    assert_eq!(store.placement_count(), 2);

    // Chunked transfer: partial parts do not change, FileEnd displays.
    let split = b64.len() / 2;
    let part = format!("FilePart=:{}", &b64[..split]);
    let outcome = iterm2(&mut store, part.as_bytes(), 0, 0);
    assert!(!outcome.changed);
    let end = format!("FileEnd=:{}", &b64[split..]);
    let outcome = iterm2(&mut store, end.as_bytes(), 0, 0);
    assert!(outcome.changed);
    assert_eq!(store.image_count(), 3);
    assert_eq!(store.placement_count(), 3);
}
