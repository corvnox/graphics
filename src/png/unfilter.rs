// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG scanline unfiltering pass.

use alloc::vec::Vec;

use super::bytes::error;
use super::filter::unfilter_row;
use super::header::Header;
use crate::error::GraphicsError;

/// Reverses PNG scanline filtering in place on the inflated image data.
pub(super) fn unfilter(mut raw: Vec<u8>, header: &Header) -> Result<Vec<u8>, GraphicsError> {
    let stride = header.stride;
    let row_bytes = header.row_bytes;
    let bpp = header.bpp;

    for y in 0..header.height_px {
        let row_start = y
            .checked_mul(stride)
            .ok_or_else(|| error("PNG scanline offset overflow"))?;
        let row_end = row_start
            .checked_add(stride)
            .ok_or_else(|| error("PNG scanline offset overflow"))?;
        if row_end > raw.len() {
            return Err(error("PNG scanline data is truncated"));
        }

        let filter = raw[row_start];
        let data_start = row_start + 1;
        let previous = if y > 0 {
            Some(data_start - stride)
        } else {
            None
        };
        unfilter_row(&mut raw, data_start, row_bytes, bpp, previous, filter)?;
    }

    Ok(raw)
}
