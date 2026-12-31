// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty unsupported command and malformed control-data tests.

use super::protocol::{assert_error_reply, handle};
use corvnox_graphics::{KittyDecoder, Limits};

#[test]
pub(super) fn rejects_unsupported_commands_and_malformed_control() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    // Unsupported transmission medium, format, compression and action.
    for (payload, code) in [
        (&b"a=T,t=f,f=100,i=8;AAAA"[..], "EBADF"),
        (&b"a=T,f=8,s=1,v=1,i=8;AAAA"[..], "EINVAL"),
        (&b"a=T,o=x,f=24,s=1,v=1,i=8;AAAA"[..], "EINVAL"),
        (&b"a=f,i=8"[..], "EINVAL"),
    ] {
        let outcome = handle(&mut decoder, payload, &limits);
        assert!(!outcome.changed, "payload {payload:?}");
        assert!(outcome.actions.is_empty(), "payload {payload:?}");
        assert_eq!(outcome.replies.len(), 1, "payload {payload:?}");
        assert_error_reply(&outcome.replies[0], 8);
        assert!(
            String::from_utf8_lossy(&outcome.replies[0]).contains(code),
            "expected {code} for {:?}",
            String::from_utf8_lossy(payload)
        );
    }

    // Malformed control data and invalid numbers.
    for payload in [
        &b"a=T,bad"[..],
        &b"a=T,i=-1,s=1,v=1;AAAA"[..],
        &b"a=T,i=4294967296,s=1,v=1;AAAA"[..],
        &b"a=T,i=abc,s=1,v=1;AAAA"[..],
        &b"a=T,m=2;AAAA"[..],
        &b"a=T,q=9,i=1;AAAA"[..],
    ] {
        let outcome = handle(&mut decoder, payload, &limits);
        assert!(outcome.actions.is_empty(), "payload {payload:?}");
        assert_eq!(outcome.replies.len(), 1, "payload {payload:?}");
        assert_error_reply(&outcome.replies[0], 0);
    }
}
