// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel canvas allocation and pixel painting.

use alloc::vec::Vec;

use super::state::Decoder;
use crate::error::GraphicsError;
use crate::types::Limits;

pub(super) fn paint(
    payload: &[u8],
    limits: &Limits,
    width: u64,
    height: u64,
    total_bytes: u64,
    pixel_len: usize,
    transparent: bool,
) -> Result<Vec<u8>, GraphicsError> {
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(pixel_len)
        .map_err(|_| GraphicsError::new("sixel image allocation failed"))?;
    pixels.resize(pixel_len, 0);

    // Second pass: replay the validated payload onto the allocated canvas.
    let mut paint = Decoder::new(payload, limits);
    paint.work_budget = Some(total_bytes);
    paint.run(Some(&mut pixels), width, height)?;

    if !transparent {
        let background = paint.registers[0];
        let background_pixel = [background.r, background.g, background.b, 255];
        for pixel in pixels.as_chunks_mut::<4>().0 {
            if pixel[3] == 0 {
                *pixel = background_pixel;
            }
        }
    }
    Ok(pixels)
}
