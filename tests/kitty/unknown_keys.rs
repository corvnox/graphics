// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty unknown control-key tolerance tests.

use super::protocol::{expect_ok_reply, handle};
use corvnox_graphics::{KittyAction, KittyDecoder, KittyPlacement, Limits};

#[test]
pub(super) fn ignores_unknown_keys() {
    let limits = Limits::default();
    let mut decoder = KittyDecoder::new();

    // Unknown keys are ignored, including feature-query keys.
    let outcome = handle(
        &mut decoder,
        b"a=p,i=3,p=4,c=2,r=1,w=100,h=50,U=1,N=1,e=T,zz=1",
        &limits,
    );
    assert!(outcome.changed);
    assert_eq!(
        outcome.actions,
        vec![KittyAction::Place {
            image_id: 3,
            placement: KittyPlacement {
                id: Some(4),
                cols: Some(2),
                rows: Some(1),
                x: 0,
                y: 0,
                x_pixel: 0,
                y_pixel: 0,
                z: 0,
            },
        }]
    );
    assert_eq!(outcome.replies, vec![expect_ok_reply(3)]);
}
