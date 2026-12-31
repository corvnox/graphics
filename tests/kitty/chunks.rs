// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty chunked transmission accumulation tests.

use super::base64::encode_base64;
use super::protocol::{control_payload, expect_ok_reply, handle, pixel};
use corvnox_graphics::{KittyAction, KittyDecoder, Limits};

#[test]
pub(super) fn accumulates_chunks_by_image_id() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let rgb = [10u8, 20, 30, 40, 50, 60];
    let encoded = encode_base64(&rgb);
    assert!(encoded.len() >= 8);
    let split = 4usize;
    let first = control_payload("a=T,f=24,s=2,v=1,i=4,c=2,r=1,m=1", &encoded[..split]);
    let outcome = handle(&mut decoder, &first, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert!(outcome.replies.is_empty());

    let second = control_payload("m=1", &encoded[split..split + 4]);
    let outcome = handle(&mut decoder, &second, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());

    let last = control_payload("m=0", &encoded[split + 4..]);
    let outcome = handle(&mut decoder, &last, &limits);
    assert!(outcome.changed);
    assert_eq!(outcome.replies, vec![expect_ok_reply(4)]);
    match &outcome.actions[0] {
        KittyAction::Transmit {
            id,
            image,
            placement,
        } => {
            assert_eq!(*id, Some(4));
            assert_eq!(pixel(image, 0, 0), [10, 20, 30, 255]);
            assert_eq!(pixel(image, 1, 0), [40, 50, 60, 255]);
            let placement = placement.as_ref().expect("placement for a=T");
            assert_eq!(placement.cols, Some(2));
            assert_eq!(placement.rows, Some(1));
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Two partial uploads keyed by id; each continuation selects its own id.
    let image_a = encode_base64(&[1u8, 2, 3]);
    let image_b = encode_base64(&[4u8, 5, 6]);
    assert_eq!(image_a.len(), 4);
    assert_eq!(image_b.len(), 4);

    let start_a = control_payload("a=t,f=24,s=1,v=1,i=8,m=1", &image_a[..2]);
    assert!(handle(&mut decoder, &start_a, &limits).actions.is_empty());
    let start_b = control_payload("a=t,f=24,s=1,v=1,i=9,m=1", &image_b[..2]);
    assert!(handle(&mut decoder, &start_b, &limits).actions.is_empty());

    let finish_a = control_payload("i=8,m=0", &image_a[2..]);
    let outcome = handle(&mut decoder, &finish_a, &limits);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(8));
            assert_eq!(pixel(image, 0, 0), [1, 2, 3, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // Active upload is still id 9, so an id-less continuation finishes it.
    let finish_b = control_payload("m=0", &image_b[2..]);
    let outcome = handle(&mut decoder, &finish_b, &limits);
    match &outcome.actions[0] {
        KittyAction::Transmit { id, image, .. } => {
            assert_eq!(*id, Some(9));
            assert_eq!(pixel(image, 0, 0), [4, 5, 6, 255]);
        }
        other => panic!("unexpected action: {other:?}"),
    }
}
