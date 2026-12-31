// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation control and compose decoding tests.

use super::protocol::{decoder_raw, has_decoder_reply};
use corvnox_graphics::{KittyAction, KittyDecoder};

#[test]
pub(super) fn decodes_animation_and_compose_actions() {
    let mut decoder = KittyDecoder::new();

    // Animation control grammar.
    let outcome = decoder_raw(&mut decoder, b"a=a,i=3,c=7,s=3,r=2,z=48,v=4");
    assert!(has_decoder_reply(&outcome, "OK"));
    match &outcome.actions[0] {
        KittyAction::ControlAnimation { image_id, control } => {
            assert_eq!(*image_id, 3);
            assert_eq!(control.state, Some(3));
            assert_eq!(control.frame, Some(2));
            assert_eq!(control.gap_ms, Some(48));
            assert_eq!(control.current_frame, Some(7));
            assert_eq!(control.loops, Some(4));
        }
        other => panic!("unexpected action: {other:?}"),
    }
    let outcome = decoder_raw(&mut decoder, b"a=a,i=3,z=10");
    assert!(outcome.actions.is_empty());
    assert!(has_decoder_reply(&outcome, "EINVAL"));
    let outcome = decoder_raw(&mut decoder, b"a=a,i=3,s=0");
    assert!(has_decoder_reply(&outcome, "OK"));

    // Compose grammar.
    let outcome = decoder_raw(
        &mut decoder,
        b"a=c,i=1,r=7,c=9,w=23,h=27,X=4,Y=8,x=1,y=3,C=1",
    );
    assert!(has_decoder_reply(&outcome, "OK"));
    match &outcome.actions[0] {
        KittyAction::Compose { image_id, compose } => {
            assert_eq!(*image_id, 1);
            assert_eq!(compose.source_frame, Some(7));
            assert_eq!(compose.dest_frame, Some(9));
            assert_eq!(compose.width, Some(23));
            assert_eq!(compose.height, Some(27));
            assert_eq!((compose.source_x, compose.source_y), (4, 8));
            assert_eq!((compose.x, compose.y), (1, 3));
            assert!(compose.overwrite);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}
