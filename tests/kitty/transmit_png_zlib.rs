// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty PNG and zlib transmission tests.

use super::base64::encode_base64;
use super::png_builder::{rgba_png, stored_zlib};
use super::protocol::{control_payload, expect_ok_reply, handle, pixel};
use corvnox_graphics::{KittyAction, KittyDecoder, Limits};

#[test]
pub(super) fn transmits_png_and_zlib() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let pixels = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let png = rgba_png(2, 1, &pixels);
    let payload = control_payload("a=t,f=100,i=9", &encode_base64(&png));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(9)]);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(9));
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 0, 0), [1, 2, 3, 4]);
            assert_eq!(pixel(image, 1, 0), [5, 6, 7, 8]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // RGB compressed with zlib.
    let rgb = [9u8, 8, 7, 6, 5, 4];
    let compressed = stored_zlib(&rgb);
    let payload = control_payload("a=t,f=24,s=2,v=1,o=z,i=10", &encode_base64(&compressed));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(10)]);
    match &outcome.actions[0] {
        KittyAction::Transmit { image, .. } => {
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 0, 0), [9, 8, 7, 255]);
            assert_eq!(pixel(image, 1, 0), [6, 5, 4, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // PNG compressed with zlib.
    let compressed_png = stored_zlib(&png);
    let payload = control_payload("a=t,f=100,o=z,i=11", &encode_base64(&compressed_png));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    match &outcome.actions[0] {
        KittyAction::Transmit { image, .. } => {
            assert_eq!((image.width, image.height), (2, 1));
            assert_eq!(pixel(image, 1, 0), [5, 6, 7, 8]);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}
