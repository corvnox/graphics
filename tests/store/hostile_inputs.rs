// SPDX-License-Identifier: GPL-3.0-or-later

//! Hostile payload resilience tests.

use super::protocol::{PIXEL_SIXEL, iterm2, kitty, sixel};
use corvnox_graphics::{GraphicsStore, Limits};

#[test]
pub(super) fn hostile_payloads_never_panic_and_capture_errors() {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(0, 0);
    // Huge cursor coordinates clamp into the placement coordinate space.
    let outcome = sixel(&mut store, PIXEL_SIXEL, u32::MAX, u32::MAX);
    assert!(outcome.changed);
    let placement = store.placements()[0];
    assert_eq!((placement.row, placement.col), (i32::MAX, i32::MAX));

    let mut store = GraphicsStore::new(Limits::default());
    let kitty_cases: &[&[u8]] = &[
        b"",
        b"G",
        b"a=T",
        b"a=T;!!!!",
        b"a=T,f=24,s=1,v=1,i=1;!!!!",
        b"a=T,f=24,s=1,v=1,i=4294967296;AAAA",
        b"a=T,f=24,s=4294967295,v=4294967295,i=2;AAAA",
        b"a=T,f=24,s=1,v=1,i=3,m=1;AAAA",
        b"m=0;AAAA",
        b"a=p,i=404,p=1",
        b"a=d,d=A",
        b"a=q,i=1,q=2",
        b"\xff\xfe\x00\x1b_G",
        b"a=T,bad",
    ];
    for payload in kitty_cases {
        let outcome = kitty(&mut store, payload, u32::MAX, u32::MAX);
        let _ = outcome.changed;
        let _ = outcome.replies;
    }

    let iterm2_cases: &[&[u8]] = &[
        b"",
        b"File=",
        b"File",
        b"File=:!!!!",
        b"File=size=999999999999999999999999:AAAA",
        b"File=width=999999999999999999999999:AAAA",
        b"File=width=20px;height=20px:AAAA",
        b"FilePart=:AAAA",
        b"FilePart=missing-equals:AAAA",
        b"FileEnd",
        b"FileEnd=",
        b"\xff\xfe\x00",
    ];
    for payload in iterm2_cases {
        let outcome = iterm2(&mut store, payload, 0, 0);
        let _ = outcome.changed;
        let _ = outcome.replies;
    }

    let sixel_cases: &[&[u8]] = &[
        b"",
        b"#",
        b"#1;2;100;0;0;1",
        b"!4294967295~",
        b"!99999999999999999999~",
        b"\"1;1;4294967295;4294967295",
        b"$-$-",
        b"\x00\x7f\x80\xff",
    ];
    for payload in sixel_cases {
        let outcome = sixel(&mut store, payload, 0, 0);
        assert!(!outcome.changed);
        assert!(outcome.replies.is_empty());
        assert!(store.last_error().is_some());
    }
}
