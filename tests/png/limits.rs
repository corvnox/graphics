// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG dimension and byte quota tests.

use super::spec::plain_png;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_oversized_dimensions_and_quotas() {
    let rows = vec![vec![0u8; 16]; 4];
    let png = plain_png(4, 4, 8, 6, None, None, &rows);

    let dimension_limited = Limits {
        max_dimension: 3,
        ..Limits::default()
    };
    let error = decode_png(&png, &dimension_limited).expect_err("dimension limit");
    assert!(
        error.message().contains("dimension"),
        "unexpected message: {}",
        error.message()
    );
    let exact_dimension = Limits {
        max_dimension: 4,
        ..Limits::default()
    };
    assert!(decode_png(&png, &exact_dimension).is_ok());

    let byte_limited = Limits {
        max_image_bytes: 63,
        ..Limits::default()
    };
    let error = decode_png(&png, &byte_limited).expect_err("byte quota");
    assert!(
        error.message().contains("bytes"),
        "unexpected message: {}",
        error.message()
    );
    let exact_bytes = Limits {
        max_image_bytes: 64,
        ..Limits::default()
    };
    let image = decode_png(&png, &exact_bytes).expect("exact byte limit");
    assert_eq!(image.pixels.len(), 64);

    let payload_limited = Limits {
        max_payload_bytes: png.len() - 1,
        ..Limits::default()
    };
    let error = decode_png(&png, &payload_limited).expect_err("payload limit");
    assert!(
        error.message().contains("payload"),
        "unexpected message: {}",
        error.message()
    );
    let exact_payload = Limits {
        max_payload_bytes: png.len(),
        ..Limits::default()
    };
    assert!(decode_png(&png, &exact_payload).is_ok());
}
