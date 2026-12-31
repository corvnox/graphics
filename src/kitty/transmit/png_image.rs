// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty PNG image payload decoding.

use super::super::replies::Failure;
use crate::base64::decode_base64;
use crate::error::GraphicsError;
use crate::png::decode_png;
use crate::types::{Limits, RgbaImage};
use crate::zlib::inflate_zlib;

/// Decodes a PNG image, optionally zlib-compressed.
pub(super) fn decode_png_image(
    data: &[u8],
    limits: &Limits,
    compressed: bool,
) -> Result<RgbaImage, Failure> {
    let decoded = decode_base64(data, limits.max_payload_bytes)
        .map_err(|_| Failure::new("EINVAL", "invalid base64 PNG payload"))?;
    let png = if compressed {
        inflate_zlib(&decoded, limits.max_payload_bytes)
            .map_err(|_| Failure::new("EINVAL", "invalid compressed PNG data"))?
    } else {
        decoded
    };
    decode_png(&png, limits).map_err(map_image_error)
}

/// Maps a bounded decoder error to a short, static protocol failure.
fn map_image_error(error: GraphicsError) -> Failure {
    let message = error.message();
    if message.contains("limit")
        || message.contains("maximum")
        || message.contains("exceeds")
        || message.contains("bytes")
    {
        Failure::new("ENOSPC", "image exceeds configured limits")
    } else {
        Failure::new("EINVAL", "invalid image data")
    }
}
