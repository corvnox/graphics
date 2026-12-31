// SPDX-License-Identifier: GPL-3.0-or-later

//! Relative placement and placeholder option decoding tests.

use super::protocol::{decoder_raw, has_decoder_reply};
use corvnox_graphics::{KittyAction, KittyDecoder};

#[test]
pub(super) fn decodes_relative_placeholder_cursor_and_source_metadata() {
    let mut decoder = KittyDecoder::new();

    let outcome = decoder_raw(
        &mut decoder,
        b"a=p,i=5,p=9,P=5,Q=4,H=2,V=-1,C=1,w=64,h=32,x=3,y=4",
    );
    assert!(outcome.changed);
    assert!(outcome.options.no_cursor_move);
    assert!(!outcome.options.unicode_placeholder);
    assert_eq!(outcome.options.parent_image, Some(5));
    assert_eq!(outcome.options.parent_placement, Some(4));
    assert_eq!(outcome.options.h_offset, 2);
    assert_eq!(outcome.options.v_offset, -1);
    assert_eq!(outcome.options.source_width, 64);
    assert_eq!(outcome.options.source_height, 32);
    match &outcome.actions[0] {
        KittyAction::Place {
            image_id,
            placement,
        } => {
            assert_eq!(*image_id, 5);
            assert_eq!(placement.id, Some(9));
            assert_eq!((placement.x, placement.y), (3, 4));
        }
        other => panic!("unexpected action: {other:?}"),
    }

    let outcome = decoder_raw(&mut decoder, b"a=p,i=5,p=10,c=3,r=2,U=1,w=10,h=20");
    assert!(outcome.options.unicode_placeholder);
    assert!(!outcome.options.no_cursor_move);
    assert_eq!(outcome.options.parent_image, None);
    assert_eq!(outcome.options.parent_placement, None);
    assert_eq!(outcome.options.source_width, 10);
    assert_eq!(outcome.options.source_height, 20);
    assert!(has_decoder_reply(&outcome, "OK"));

    // Virtual placements cannot be relative.
    let outcome = decoder_raw(&mut decoder, b"a=p,i=5,p=11,P=5,Q=9,U=1");
    assert!(outcome.actions.is_empty());
    assert!(has_decoder_reply(&outcome, "EINVAL"));
}
