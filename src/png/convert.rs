// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG pixel expansion into straight-alpha RGBA8.

use alloc::vec::Vec;

use super::bytes::error;
use super::header::Header;
use super::sample::convert_sample;
use crate::error::GraphicsError;

/// Expands unfiltered PNG pixel data into straight-alpha RGBA8.
pub(super) fn convert_to_rgba(
    raw: &[u8],
    header: &Header,
    palette: Option<&[[u8; 4]]>,
    trns_gray: Option<u16>,
    trns_rgb: Option<(u16, u16, u16)>,
) -> Result<Vec<u8>, GraphicsError> {
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(header.out_len)
        .map_err(|_| error("PNG image allocation failed"))?;
    pixels.resize(header.out_len, 0);

    let mut out = 0usize;
    for y in 0..header.height_px {
        let row_start = y * header.stride + 1;
        for x in 0..header.width_px {
            let start = row_start + x * header.bpp;
            let sample = &raw[start..start + header.bpp];
            let rgba = convert_sample(header, sample, palette, trns_gray, trns_rgb)?;

            let end = out + 4;
            let destination = pixels
                .get_mut(out..end)
                .ok_or_else(|| error("PNG pixel output overflow"))?;
            destination.copy_from_slice(&rgba);
            out = end;
        }
    }

    Ok(pixels)
}
