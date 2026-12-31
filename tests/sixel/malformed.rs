// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel malformed input tests.

use corvnox_graphics::{Limits, decode_sixel};

#[test]
pub(super) fn rejects_malformed_input() {
    let limits = Limits::default();
    let cases: &[&[u8]] = &[
        b"",
        b"$-",
        b"\"1;1;0;0",
        b"#",
        b"#1;2;100;0",
        b"#1;2;100;0;0;1",
        b"#1;2;101;0;0",
        b"#1;2;0;0;101",
        b"#1;1;0;0;0",
        b"#1;2",
        b"#1;2;",
        b"#1024;2;0;0;0",
        b"!~",
        b"!5",
        b"!5#1",
        b"!99999999999999999999~",
        b" ",
        b"\n",
        b"\x00",
        b"\x7f",
        b"\x80",
        b"\"",
        b"\"1;1;2",
        b"\"1;1;2;2;3",
        b"\"1;1;2;x",
        b"\"1;2;2;2;",
        b"#1;2;0;0;0\xff",
    ];

    for payload in cases {
        match decode_sixel([0, 0, 0], payload, &limits) {
            Ok(image) => panic!("payload {payload:?} should be rejected, got {image:?}"),
            Err(error) => assert!(!error.message().is_empty()),
        }
    }
}
