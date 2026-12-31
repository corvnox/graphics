// SPDX-License-Identifier: GPL-3.0-or-later

//! Non-direct kitty transmission media rejection tests.

use super::encoding::ESC_G;
use super::protocol::{decoder_raw, has_decoder_reply, has_reply, kitty_raw, reply_text};
use corvnox_graphics::{GraphicsStore, KittyDecoder, Limits};

#[test]
pub(super) fn file_temp_and_shared_memory_media_are_rejected() {
    let mut decoder = KittyDecoder::new();
    let cases: &[&[u8]] = &[
        b"a=t,i=8,t=f;L2V0Yy9wYXNzd2Q=",
        b"a=T,f=100,i=9,t=t;AAAA",
        b"a=t,f=32,s=1,v=1,i=10,t=s;AAAA",
        b"a=f,i=11,f=32,s=1,v=1,t=f;AAAA",
        b"a=q,i=12,t=s",
        b"a=q,i=13,t=t",
    ];
    for payload in cases {
        let outcome = decoder_raw(&mut decoder, payload);
        assert!(outcome.actions.is_empty(), "payload {payload:?}");
        assert!(!outcome.changed, "payload {payload:?}");
        assert!(
            has_decoder_reply(&outcome, "EBADF"),
            "expected EBADF for {:?}: {:?}",
            String::from_utf8_lossy(payload),
            outcome
                .replies
                .iter()
                .map(|reply| reply_text(reply))
                .collect::<Vec<_>>()
        );
        assert!(outcome.replies[0].starts_with(ESC_G));
    }

    // Direct queries without data still succeed.
    let outcome = decoder_raw(&mut decoder, b"a=q,i=14,t=d");
    assert!(has_decoder_reply(&outcome, "OK"));

    // The store performs no image/placement mutation for rejected media.
    let mut store = GraphicsStore::new(Limits::default());
    for payload in cases {
        let outcome = kitty_raw(&mut store, payload, 0, 0);
        assert!(has_reply(&outcome, "EBADF"));
        assert!(store.last_error().is_some());
        assert_eq!(store.image_count(), 0);
        assert_eq!(store.placement_count(), 0);
    }
}
