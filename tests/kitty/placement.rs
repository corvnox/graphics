// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty placement geometry and transmit-placement tests.

use super::base64::encode_base64;
use super::protocol::{assert_error_reply, control_payload, expect_ok_reply, handle};
use corvnox_graphics::{KittyAction, KittyDecoder, KittyPlacement, Limits};

#[test]
pub(super) fn places_and_transmits_with_placement_geometry() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let outcome = handle(
        &mut decoder,
        b"a=p,i=5,p=9,c=3,r=2,x=1,y=2,X=4,Y=5,z=-1",
        &limits,
    );
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(5)]);
    assert_eq!(
        outcome.actions,
        vec![KittyAction::Place {
            image_id: 5,
            placement: KittyPlacement {
                id: Some(9),
                cols: Some(3),
                rows: Some(2),
                x: 1,
                y: 2,
                x_pixel: 4,
                y_pixel: 5,
                z: -1,
            },
        }]
    );

    let rgb = [1u8, 2, 3, 4, 5, 6];
    let payload = control_payload("a=T,f=24,s=2,v=1,i=6,X=3,Y=4,z=2", &encode_base64(&rgb));
    let mut decoder2 = KittyDecoder::new();
    let outcome = decoder2.handle(&payload, &limits, 10, 10);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(6)]);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(6));
            assert_eq!(image.pixels.len(), 8);
            let placement = placement.as_ref().expect("placement for a=T");
            assert_eq!(
                *placement,
                KittyPlacement {
                    id: None,
                    cols: Some(1),
                    rows: Some(1),
                    x: 0,
                    y: 0,
                    x_pixel: 3,
                    y_pixel: 4,
                    z: 2,
                }
            );
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Omitted c/r derive from the image size and cell dimensions.
    let rgba = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let payload = control_payload("a=T,s=2,v=2,i=12", &encode_base64(&rgba));
    let mut decoder3 = KittyDecoder::new();
    let outcome = decoder3.handle(&payload, &limits, 1, 1);
    match &outcome.actions[0] {
        KittyAction::Transmit { placement, .. } => {
            let placement = placement.as_ref().expect("placement for a=T");
            assert_eq!(placement.cols, Some(2));
            assert_eq!(placement.rows, Some(2));
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Missing image id cannot be placed.
    let outcome = handle(&mut decoder, b"a=p,c=2", &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);
}
