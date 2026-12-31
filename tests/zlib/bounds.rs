// SPDX-License-Identifier: GPL-3.0-or-later

//! Output limit and backreference bound tests.

use super::bitwriter::{BitWriter, zlib_stream};
use super::encoding::{adler32, start_fixed_block, write_fixed_symbol};
use super::vectors::{
    DYNAMIC_ZLIB, FIXED_PLAIN, FIXED_ZLIB, STORED_PLAIN, STORED_ZLIB, dynamic_plain,
};
use corvnox_graphics::inflate_zlib;

#[test]
pub(super) fn enforces_max_output_limit() {
    let stored = inflate_zlib(STORED_ZLIB, STORED_PLAIN.len()).expect("exact stored cap");
    assert_eq!(stored, STORED_PLAIN);
    assert!(inflate_zlib(STORED_ZLIB, STORED_PLAIN.len() - 1).is_err());
    assert!(inflate_zlib(STORED_ZLIB, 0).is_err());

    let fixed = inflate_zlib(FIXED_ZLIB, FIXED_PLAIN.len()).expect("exact fixed cap");
    assert_eq!(fixed, FIXED_PLAIN);
    assert!(inflate_zlib(FIXED_ZLIB, FIXED_PLAIN.len() - 1).is_err());

    let expected = dynamic_plain();
    let dynamic = inflate_zlib(DYNAMIC_ZLIB, expected.len()).expect("exact dynamic cap");
    assert_eq!(dynamic, expected);
    assert!(inflate_zlib(DYNAMIC_ZLIB, expected.len() - 1).is_err());
}

#[test]
pub(super) fn decodes_overlapping_backreference_and_bounds_expansion() {
    let expected = vec![b'a'; 259];

    let mut writer = BitWriter::new();
    start_fixed_block(&mut writer);
    write_fixed_symbol(&mut writer, u16::from(b'a'));
    write_fixed_symbol(&mut writer, 285); // Length 258.
    writer.write_code(0, 5); // Distance code 0, distance 1.
    write_fixed_symbol(&mut writer, 256); // End of block.

    let stream = zlib_stream(writer, adler32(&expected));
    assert_eq!(
        inflate_zlib(&stream, expected.len()).expect("exact bound"),
        expected
    );
    assert!(inflate_zlib(&stream, expected.len() - 1).is_err());
    assert!(inflate_zlib(&stream, 16).is_err());
    assert!(inflate_zlib(&stream, 0).is_err());
}
