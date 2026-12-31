// SPDX-License-Identifier: GPL-3.0-or-later

//! Delete selector action decoding tests.

use super::protocol::decoder_raw;
use corvnox_graphics::{KittyAction, KittyDecoder, KittyDelete};

#[test]
pub(super) fn decode_delete_selector_actions() {
    let mut decoder = KittyDecoder::new();
    let cases: &[(&[u8], KittyDelete)] = &[
        (
            b"a=d,d=p,x=2,y=3",
            KittyDelete::Cell {
                row: 2,
                col: 1,
                z: None,
            },
        ),
        (b"a=d,d=c", KittyDelete::Cursor),
        (
            b"a=d,d=q,x=2,y=3,z=-1",
            KittyDelete::Cell {
                row: 2,
                col: 1,
                z: Some(-1),
            },
        ),
        (b"a=d,d=x,x=5", KittyDelete::Column(4)),
        (b"a=d,d=y,y=6", KittyDelete::Row(5)),
        (b"a=d,d=r,x=2,y=9", KittyDelete::Range { start: 2, end: 9 }),
        (b"a=d,d=f,i=3", KittyDelete::Frames(3)),
    ];
    for (payload, expected) in cases {
        let outcome = decoder_raw(&mut decoder, payload);
        assert_eq!(outcome.actions, vec![KittyAction::Delete(*expected)]);
        assert!(outcome.changed, "payload {payload:?}");
        assert!(outcome.replies.is_empty());
    }
    // Unsupported/back-compat selector remains ignored.
    let outcome = decoder_raw(&mut decoder, b"a=d,d=z,z=-1");
    assert_eq!(
        outcome.actions,
        vec![KittyAction::Delete(KittyDelete::Ignore)]
    );
    assert!(!outcome.changed);
}
