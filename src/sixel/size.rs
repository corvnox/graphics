// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel canvas dimension and allocation-size validation.

use super::state::Decoder;
use crate::error::GraphicsError;
use crate::types::Limits;

pub(super) fn compute_size(
    scan: &Decoder<'_>,
    limits: &Limits,
) -> Result<(u64, u64, usize), GraphicsError> {
    let width = if scan.declared_width > 0 {
        scan.declared_width
    } else {
        scan.drawn_width
    };
    let height = if scan.declared_height > 0 {
        scan.declared_height
    } else {
        scan.drawn_height
    };

    if width == 0 || height == 0 {
        return Err(GraphicsError::new("sixel image has zero dimensions"));
    }

    let max_dimension = u64::from(limits.max_dimension);
    if width > max_dimension || height > max_dimension {
        return Err(GraphicsError::new(
            "sixel dimensions exceed maximum dimension",
        ));
    }

    let total_bytes = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("sixel image size overflow"))?;
    if total_bytes > limits.max_image_bytes as u64 {
        return Err(GraphicsError::new(
            "sixel image exceeds maximum image bytes",
        ));
    }
    let pixel_len = usize::try_from(total_bytes)
        .map_err(|_| GraphicsError::new("sixel image exceeds addressable size"))?;
    Ok((width, height, pixel_len))
}
