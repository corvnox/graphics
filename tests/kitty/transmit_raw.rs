// SPDX-License-Identifier: GPL-3.0-or-later

//! Raw RGB and RGBA kitty transmission tests.

use super::base64::encode_base64;
use super::protocol::{control_payload, expect_ok_reply, handle, pixel};
use corvnox_graphics::{KittyAction, KittyDecoder, Limits};

#[test]
pub(super) fn transmits_rgb_and_rgba() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let rgb = [255u8, 0, 0, 0, 255, 0];
    let payload = control_payload("a=t,f=24,s=2,v=1,i=7", &encode_base64(&rgb));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(7)]);
    assert_eq!(outcome.actions.len(), 1);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(7));
            assert!(placement.is_none());
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 0, 0), [255, 0, 0, 255]);
            assert_eq!(pixel(image, 1, 0), [0, 255, 0, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // f=32 is the default format; i=0 means no id and therefore no OK reply.
    let rgba = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let payload = control_payload("a=t,s=1,v=2,i=0", &encode_base64(&rgba));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert!(outcome.replies.is_empty());
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, None);
            assert!(placement.is_none());
            assert_eq!((image.width, image.height), (1, 2));
            assert_eq!(pixel(image, 0, 0), [1, 2, 3, 4]);
            assert_eq!(pixel(image, 0, 1), [5, 6, 7, 8]);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}
