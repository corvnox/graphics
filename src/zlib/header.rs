// SPDX-License-Identifier: GPL-3.0-or-later

//! RFC 1950 zlib stream header validation.

use super::error::error;
use crate::error::GraphicsError;

pub(super) fn validate(input: &[u8]) -> Result<(), GraphicsError> {
    let Some(&cmf) = input.first() else {
        return Err(error("zlib stream is truncated"));
    };
    let Some(&flg) = input.get(1) else {
        return Err(error("zlib stream is truncated"));
    };

    if cmf & 0x0F != 8 {
        return Err(error("unsupported zlib compression method"));
    }
    if cmf >> 4 > 7 {
        return Err(error("invalid zlib window size"));
    }
    if ((u16::from(cmf) << 8) | u16::from(flg)) % 31 != 0 {
        return Err(error("invalid zlib header check"));
    }
    if flg & 0x20 != 0 {
        return Err(error("zlib preset dictionary is not supported"));
    }
    Ok(())
}
