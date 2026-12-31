// SPDX-License-Identifier: GPL-3.0-or-later

//! Canvas allocation, rectangle extraction and image cloning.

use alloc::vec::Vec;

use super::rect::Rect;
use crate::error::GraphicsError;
use crate::types::RgbaImage;

/// Allocates a canvas filled with a `0xRRGGBBAA` background color.
pub(crate) fn background_canvas(
    width: u32,
    height: u32,
    color: u32,
) -> Result<RgbaImage, GraphicsError> {
    let pixels_u64 = u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("image dimensions exceed addressable size"))?;
    let len = usize::try_from(pixels_u64)
        .map_err(|_| GraphicsError::new("image dimensions exceed addressable size"))?;
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(len)
        .map_err(|_| GraphicsError::new("out of memory"))?;
    let rgba = [
        (color >> 24) as u8,
        (color >> 16) as u8,
        (color >> 8) as u8,
        color as u8,
    ];
    for _ in 0..(len / 4) {
        pixels.extend_from_slice(&rgba);
    }
    RgbaImage::new(width, height, pixels)
}

/// Copies a rectangle out of a frame into a bounded temporary buffer.
pub(crate) fn extract_rect(image: &RgbaImage, rect: Rect) -> Result<Vec<u8>, GraphicsError> {
    let len_u64 = u64::from(rect.width)
        .checked_mul(u64::from(rect.height))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("rectangle dimensions overflow"))?;
    let len = usize::try_from(len_u64)
        .map_err(|_| GraphicsError::new("rectangle dimensions overflow"))?;
    let mut out = Vec::new();
    out.try_reserve_exact(len)
        .map_err(|_| GraphicsError::new("out of memory"))?;
    let row_bytes = usize::try_from(rect.width)
        .ok()
        .and_then(|width| width.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("rectangle dimensions overflow"))?;
    for row in 0..rect.height {
        let start = ((rect.y + row) as usize)
            .checked_mul(image.width as usize)
            .and_then(|offset| offset.checked_add(rect.x as usize))
            .and_then(|offset| offset.checked_mul(4))
            .ok_or_else(|| GraphicsError::new("rectangle offset overflow"))?;
        let end = start
            .checked_add(row_bytes)
            .ok_or_else(|| GraphicsError::new("rectangle offset overflow"))?;
        let slice = image
            .pixels
            .get(start..end)
            .ok_or_else(|| GraphicsError::new("rectangle out of bounds"))?;
        out.extend_from_slice(slice);
    }
    Ok(out)
}

/// Clones an RGBA image with fallible allocation.
pub(crate) fn clone_image(image: &RgbaImage) -> Result<RgbaImage, GraphicsError> {
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(image.pixels.len())
        .map_err(|_| GraphicsError::new("out of memory"))?;
    pixels.extend_from_slice(&image.pixels);
    RgbaImage::new(image.width, image.height, pixels)
}
