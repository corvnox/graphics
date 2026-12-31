// SPDX-License-Identifier: GPL-3.0-or-later

//! Valid zlib stream decoding tests.

use super::vectors::{
    DYNAMIC_ZLIB, EMPTY_ZLIB, FIXED_PLAIN, FIXED_ZLIB, MULTI_ZLIB, STORED_PLAIN, STORED_ZLIB,
    dynamic_plain, multi_plain,
};
use corvnox_graphics::inflate_zlib;

#[test]
pub(super) fn decodes_stored_block() {
    let output = inflate_zlib(STORED_ZLIB, STORED_PLAIN.len()).expect("stored block");
    assert_eq!(output, STORED_PLAIN);
}

#[test]
pub(super) fn decodes_fixed_huffman_block() {
    let output = inflate_zlib(FIXED_ZLIB, FIXED_PLAIN.len()).expect("fixed block");
    assert_eq!(output, FIXED_PLAIN);
}

#[test]
pub(super) fn decodes_dynamic_huffman_block() {
    let expected = dynamic_plain();
    let output = inflate_zlib(DYNAMIC_ZLIB, expected.len()).expect("dynamic block");
    assert_eq!(output, expected);
}

#[test]
pub(super) fn decodes_multiple_blocks() {
    let expected = multi_plain();
    let output = inflate_zlib(MULTI_ZLIB, expected.len()).expect("multiple blocks");
    assert_eq!(output, expected);
}

#[test]
pub(super) fn decodes_empty_stream_with_zero_limit() {
    assert_eq!(
        inflate_zlib(EMPTY_ZLIB, 0).expect("empty stream"),
        Vec::<u8>::new()
    );
}
