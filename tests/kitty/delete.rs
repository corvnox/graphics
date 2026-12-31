// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty delete action decoding tests.

use super::protocol::handle;
use corvnox_graphics::{KittyAction, KittyDecoder, KittyDelete, Limits};

#[test]
pub(super) fn deletes_images_and_placements() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    let cases: &[(&[u8], KittyDelete, bool)] = &[
        (b"a=d", KittyDelete::AllPlacements, true),
        (b"a=d,d=a", KittyDelete::AllPlacements, true),
        (b"a=d,d=A", KittyDelete::All, true),
        (b"a=d,d=i,i=5", KittyDelete::Image(5), true),
        (b"a=d,d=I,i=6", KittyDelete::Image(6), true),
        (b"a=d,d=i,i=5,p=2", KittyDelete::Placement(2), true),
        (b"a=d,d=p,p=8", KittyDelete::Placement(8), true),
        (b"a=d,d=z,z=-1", KittyDelete::Ignore, false),
        (b"a=d,d=i", KittyDelete::Ignore, false),
    ];

    for (payload, expected, changed) in cases {
        let outcome = handle(&mut decoder, payload, &limits);
        assert_eq!(outcome.actions, vec![KittyAction::Delete(*expected)]);
        assert_eq!(outcome.changed, *changed, "payload {payload:?}");
        assert!(outcome.replies.is_empty());
    }
}
