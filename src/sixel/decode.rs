// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded sixel decoding entry point.

use super::paint::paint;
use super::size::compute_size;
use super::state::Decoder;
use crate::error::GraphicsError;
use crate::types::{Limits, RgbaImage};

/// Decodes a sixel payload into an RGBA image.
///
/// `params` are the DECSIXEL introducer parameters `[P1, P2, P3]`. `P2 == 1`
/// selects a transparent background; every other value fills unpainted pixels
/// with the final value of color register 0 (black unless redefined). Sixel
/// color components in `#Pc;2;r;g;b` are in `0..=100` and are rounded to
/// `0..=255`. Raster attributes (`"Pan;Pad;Ph;Pv`) with non-zero `Ph`/`Pv`
/// declare the canvas size and clip drawing to it; otherwise the canvas is the
/// extent reached by sixel data, with each sixel band being six pixels tall.
///
/// # Errors
///
/// Returns [`GraphicsError`] for malformed payload bytes or parameters,
/// unsupported color specifications, zero-sized images, or inputs that exceed
/// the provided [`Limits`].
pub fn decode_sixel(
    params: [u32; 3],
    payload: &[u8],
    limits: &Limits,
) -> Result<RgbaImage, GraphicsError> {
    if payload.len() > limits.max_payload_bytes {
        return Err(GraphicsError::new(
            "sixel payload exceeds maximum payload bytes",
        ));
    }

    let transparent = params[1] == 1;

    // First pass: validate syntax and limits without allocating pixel storage.
    let mut scan = Decoder::new(payload, limits);
    scan.run(None, 0, 0)?;
    let (width, height, pixel_len) = compute_size(&scan, limits)?;
    let total_bytes = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("sixel image size overflow"))?;
    let pixels = paint(
        payload,
        limits,
        width,
        height,
        total_bytes,
        pixel_len,
        transparent,
    )?;

    let width = u32::try_from(width)
        .map_err(|_| GraphicsError::new("sixel width exceeds addressable size"))?;
    let height = u32::try_from(height)
        .map_err(|_| GraphicsError::new("sixel height exceeds addressable size"))?;

    RgbaImage::new(width, height, pixels)
}
