// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty query and quiet-mode reply tests.

use super::base64::encode_base64;
use super::protocol::{assert_error_reply, control_payload, expect_ok_reply, handle};
use corvnox_graphics::{KittyAction, KittyDecoder, Limits};

#[test]
pub(super) fn queries_and_replies() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let outcome = handle(&mut decoder, b"a=q,i=12", &limits);
    assert!(!outcome.changed);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(12) }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(12)]);

    let outcome = handle(&mut decoder, b"a=q", &limits);
    assert!(!outcome.changed);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: None }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(0)]);

    // A query with valid image data validates it without transmitting.
    let rgb = [1u8, 2, 3];
    let payload = control_payload("a=q,i=31,s=1,v=1,t=d,f=24", &encode_base64(&rgb));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(!outcome.changed);
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(31) }]);
    assert_eq!(outcome.replies, vec![expect_ok_reply(31)]);

    // A query with invalid image data reports an error.
    let bad = [1u8, 2, 3, 4];
    let payload = control_payload("a=q,i=32,s=1,v=1,f=24", &encode_base64(&bad));
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 32);

    // Quiet mode 1 suppresses OK but not errors.
    let outcome = handle(&mut decoder, b"a=q,i=13,q=1", &limits);
    assert!(outcome.replies.is_empty());
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(13) }]);

    let payload = control_payload("a=T,f=24,s=1,v=1,i=14,q=1", b"!!!!");
    let outcome = handle(&mut decoder, &payload, &limits);
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 14);

    // Quiet mode 2 suppresses everything.
    let payload = control_payload("a=T,f=24,s=1,v=1,i=15,q=2", b"!!!!");
    let outcome = handle(&mut decoder, &payload, &limits);
    assert!(outcome.replies.is_empty());

    let outcome = handle(&mut decoder, b"a=q,i=16,q=2", &limits);
    assert!(outcome.replies.is_empty());
    assert_eq!(outcome.actions, vec![KittyAction::Query { id: Some(16) }]);
}
