// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty image validation and quota error tests.

use super::base64::encode_base64;
use super::protocol::{assert_error_reply, control_payload, handle};
use corvnox_graphics::{KittyDecoder, Limits};

#[test]
pub(super) fn rejects_invalid_and_oversized_images() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    // Invalid base64 image payload.
    let payload = control_payload("a=T,f=24,s=1,v=1,i=8", b"!!!!");
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);
    assert!(String::from_utf8_lossy(&outcome.replies[0]).contains("EINVAL"));

    // Wrong raw pixel count.
    let payload = control_payload("a=T,f=24,s=2,v=1,i=8", &encode_base64(&[1, 2, 3]));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);

    // Dimension limit.
    let small_dim = Limits {
        max_dimension: 1,
        ..Limits::default()
    };
    let payload = control_payload("a=T,f=24,s=2,v=1,i=8", &encode_base64(&[1; 6]));
    let outcome = handle(&mut decoder, &payload, &small_dim);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);
    assert!(String::from_utf8_lossy(&outcome.replies[0]).contains("ENOSPC"));

    // Decoded image byte limit.
    let small_bytes = Limits {
        max_image_bytes: 3,
        ..Limits::default()
    };
    let payload = control_payload("a=T,s=1,v=1,i=8", &encode_base64(&[1, 2, 3, 4]));
    let outcome = handle(&mut decoder, &payload, &small_bytes);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);

    // Payload limit.
    let small_payload = Limits {
        max_payload_bytes: 3,
        ..Limits::default()
    };
    let payload = control_payload("a=T,f=24,s=1,v=1,i=8", &encode_base64(&[1, 2, 3]));
    let outcome = handle(&mut decoder, &payload, &small_payload);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 8);
}
