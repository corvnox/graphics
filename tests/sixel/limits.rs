// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel quota and limit tests.

use corvnox_graphics::{Limits, decode_sixel};

#[test]
pub(super) fn rejects_oversized_dimensions_and_arithmetic_overflow() {
    let small = Limits {
        max_dimension: 4,
        ..Limits::default()
    };
    for payload in [
        &b"\"1;1;5;4"[..],
        &b"\"1;1;4;5"[..],
        &b"!5~"[..],
        &b"\"1;1;4294967295;1"[..],
        &b"\"1;1;1;99999999999999999999"[..],
    ] {
        let error = decode_sixel([0, 0, 0], payload, &small).expect_err("oversized sixel");
        assert!(!error.message().is_empty());
    }

    let banded = Limits {
        max_dimension: 12,
        ..Limits::default()
    };
    let error = decode_sixel([0, 0, 0], b"~-~-~", &banded).expect_err("third band too tall");
    assert!(!error.message().is_empty());

    let error =
        decode_sixel([0, 0, 0], b"!4294967295~", &Limits::default()).expect_err("huge repeat");
    assert!(!error.message().is_empty());
}

#[test]
pub(super) fn rejects_oversized_image_bytes_before_allocation() {
    let limits = Limits {
        max_dimension: 64,
        max_image_bytes: 16,
        ..Limits::default()
    };
    let error =
        decode_sixel([0, 0, 0], b"\"1;1;4;4#1;2;100;0;0@", &limits).expect_err("too many bytes");
    assert!(error.message().contains("bytes"));

    let exact = Limits {
        max_dimension: 64,
        max_image_bytes: 64,
        ..Limits::default()
    };
    let image =
        decode_sixel([0, 0, 0], b"\"1;1;4;4#1;2;100;0;0@", &exact).expect("exact byte limit");
    assert_eq!(image.width, 4);
    assert_eq!(image.height, 4);
}

#[test]
pub(super) fn rejects_payload_over_limit() {
    let limits = Limits {
        max_payload_bytes: 4,
        ..Limits::default()
    };
    let error = decode_sixel([0, 0, 0], b"\"1;1;1;1", &limits).expect_err("payload too large");
    assert!(error.message().contains("payload"));
}
