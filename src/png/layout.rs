// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG header layout and size arithmetic.

use super::bytes::error;
use super::header::Header;
use crate::error::GraphicsError;
use crate::types::Limits;

pub(super) fn build_header(
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    channels: usize,
    limits: &Limits,
) -> Result<Header, GraphicsError> {
    let bytes_per_sample = usize::from(bit_depth / 8);
    let bpp = channels * bytes_per_sample;
    let bpp_u64 = u64::try_from(bpp).map_err(|_| error("PNG pixel size overflow"))?;
    let width_u64 = u64::from(width);
    let height_u64 = u64::from(height);

    let row_bytes_u64 = width_u64
        .checked_mul(bpp_u64)
        .ok_or_else(|| error("PNG row size overflow"))?;
    let raw_len_u64 = row_bytes_u64
        .checked_add(1)
        .and_then(|stride| stride.checked_mul(height_u64))
        .ok_or_else(|| error("PNG image data size overflow"))?;
    let out_u64 = width_u64
        .checked_mul(height_u64)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| error("PNG image size overflow"))?;
    if out_u64 > limits.max_image_bytes as u64 {
        return Err(error("PNG image exceeds maximum image bytes"));
    }

    let out_len =
        usize::try_from(out_u64).map_err(|_| error("PNG image exceeds addressable size"))?;
    let row_bytes =
        usize::try_from(row_bytes_u64).map_err(|_| error("PNG row exceeds addressable size"))?;
    let raw_len = usize::try_from(raw_len_u64)
        .map_err(|_| error("PNG image data exceeds addressable size"))?;
    let width_px =
        usize::try_from(width).map_err(|_| error("PNG image exceeds addressable size"))?;
    let height_px =
        usize::try_from(height).map_err(|_| error("PNG image exceeds addressable size"))?;
    let stride = row_bytes
        .checked_add(1)
        .ok_or_else(|| error("PNG row size overflow"))?;

    Ok(Header {
        width,
        height,
        width_px,
        height_px,
        bit_depth,
        color_type,
        bpp,
        row_bytes,
        stride,
        raw_len,
        out_len,
    })
}
