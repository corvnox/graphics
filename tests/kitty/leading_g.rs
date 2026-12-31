// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty leading-G and unsigned identifier tests.

use super::base64::encode_base64;
use super::protocol::{assert_error_reply, control_payload, expect_ok_reply, handle, pixel};
use corvnox_graphics::{KittyAction, KittyDecoder, Limits};

#[test]
pub(super) fn handles_leading_g_and_unsigned_ids() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let rgb = [10u8, 20, 30];
    let payload = control_payload("Ga=T,f=24,s=1,v=1,i=4294967295", &encode_base64(&rgb));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(u32::MAX)]);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(u32::MAX));
            assert_eq!(pixel(image, 0, 0), [10, 20, 30, 255]);
            assert!(placement.is_some());
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Leading G is optional on every payload form, including queries.
    let outcome = handle(&mut decoder, b"Ga=q,i=77", &limits);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(77) }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(77)]);

    // Leading G on a chunked continuation as well.
    let rgb = [1u8, 2, 3, 4, 5, 6];
    let encoded = encode_base64(&rgb);
    let first = control_payload("Ga=T,f=24,s=2,v=1,i=21,m=1", &encoded[..4]);
    assert!(handle(&mut decoder, &first, &limits).actions.is_empty());
    let last = control_payload("Gm=0", &encoded[4..]);
    let outcome = handle(&mut decoder, &last, &limits);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(21));
            assert_eq!(pixel(image, 1, 0), [4, 5, 6, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Zero id is treated as absent, not as an error.
    let payload = control_payload("a=t,f=24,s=1,v=1,i=0", &encode_base64(&rgb[..3]));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.replies.is_empty());
    match &outcome.actions[0] {
        KittyAction::Transmit { id, .. } => assert_eq!(*id, None),
        other => panic!("unexpected action: {other:?}"),
    }

    // Negative ids are rejected as malformed control data.
    let payload = control_payload("a=t,f=24,s=1,v=1,i=-1", &encode_base64(&rgb[..3]));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);
}
