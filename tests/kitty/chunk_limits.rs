// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty chunk limit and abort tests.

use super::protocol::{assert_error_reply, control_payload, handle};
use corvnox_graphics::{KittyAction, KittyDecoder, KittyDelete, Limits};

#[test]
pub(super) fn bounds_chunk_accumulation_and_aborts_on_delete() {
    let limits = Limits {
        max_payload_bytes: 8,
        ..Limits::default()
    };
    let mut decoder = KittyDecoder::new();

    let start = control_payload("a=t,f=24,s=1,v=1,i=3,m=1", b"AAAA");
    let outcome = handle(&mut decoder, &start, &limits);
    assert!(outcome.actions.is_empty());
    assert!(outcome.replies.is_empty());

    // 4 + 8 bytes exceeds max_payload_bytes = 8.
    let overflow = control_payload("m=0", b"AAAAAAAA");
    let outcome = handle(&mut decoder, &overflow, &limits);
    assert!(!outcome.changed);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 3);
    assert!(String::from_utf8_lossy(&outcome.replies[0]).contains("ENOSPC"));

    // The failed upload was discarded.
    let orphan = control_payload("m=0", b"AAAA");
    let outcome = handle(&mut decoder, &orphan, &limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);

    // A delete command aborts a partially received upload.
    let big_limits = Limits::default();
    let start = control_payload("a=t,f=24,s=1,v=1,i=5,m=1", b"AA");
    assert!(handle(&mut decoder, &start, &big_limits).actions.is_empty());
    let delete = handle(&mut decoder, b"a=d,d=a", &big_limits);
    assert_eq!(
        delete.actions,
        vec![KittyAction::Delete(KittyDelete::AllPlacements)]
    );
    let continuation = control_payload("m=0", b"AA==");
    let outcome = handle(&mut decoder, &continuation, &big_limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);

    // Explicit reset also discards pending chunk state.
    let start = control_payload("a=t,f=24,s=1,v=1,i=6,m=1", b"AA");
    assert!(handle(&mut decoder, &start, &big_limits).actions.is_empty());
    decoder.reset();
    let continuation = control_payload("m=0", b"AA==");
    let outcome = handle(&mut decoder, &continuation, &big_limits);
    assert!(outcome.actions.is_empty());
    assert_eq!(outcome.replies.len(), 1);
    assert_error_reply(&outcome.replies[0], 0);
}
