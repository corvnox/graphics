// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG chunk CRC rejection tests.

use super::inspect::chunk_offset;
use super::spec::plain_png;
use corvnox_graphics::{Limits, decode_png};

#[test]
pub(super) fn rejects_bad_chunk_crc() {
    let rows = vec![vec![1, 2, 3, 4]];
    let png = plain_png(1, 1, 8, 6, None, None, &rows);
    assert!(decode_png(&png, &Limits::default()).is_ok());

    for kind in [b"IHDR", b"IDAT", b"IEND"] {
        let mut corrupt = png.clone();
        let offset = chunk_offset(&corrupt, kind);
        let length = usize::try_from(u32::from_be_bytes(
            corrupt[offset..offset + 4]
                .try_into()
                .expect("chunk length"),
        ))
        .expect("chunk length fits usize");
        corrupt[offset + 8 + length] ^= 0x01;
        let error = decode_png(&corrupt, &Limits::default()).expect_err("bad crc");
        assert!(
            error.message().contains("CRC"),
            "unexpected message: {}",
            error.message()
        );
    }
}
