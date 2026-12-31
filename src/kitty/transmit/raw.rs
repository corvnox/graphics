// SPDX-License-Identifier: GPL-3.0-or-later

//! Raw RGB/RGBA kitty image payload decoding.

use alloc::vec::Vec;

use super::super::control::Control;
use super::super::replies::Failure;
use crate::base64::decode_base64;
use crate::types::{Limits, RgbaImage};
use crate::zlib::inflate_zlib;

/// Decodes raw RGB or RGBA pixel data, optionally zlib-compressed.
pub(super) fn decode_raw_image(
    control: &Control,
    data: &[u8],
    limits: &Limits,
    format: u32,
    compressed: bool,
) -> Result<RgbaImage, Failure> {
    let width = control.width;
    let height = control.height;
    if width == 0 || height == 0 {
        return Err(Failure::new("EINVAL", "zero image dimensions"));
    }
    if width > limits.max_dimension || height > limits.max_dimension {
        return Err(Failure::new(
            "ENOSPC",
            "image dimensions exceed maximum dimension",
        ));
    }

    let bytes_per_pixel = if format == 24 { 3u64 } else { 4u64 };
    let pixels_u64 = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or(Failure::new("EINVAL", "image dimensions overflow"))?;
    let rgba_bytes = pixels_u64
        .checked_mul(4)
        .ok_or(Failure::new("EINVAL", "image dimensions overflow"))?;
    if rgba_bytes > limits.max_image_bytes as u64 {
        return Err(Failure::new("ENOSPC", "image exceeds maximum image bytes"));
    }
    let raw_bytes = pixels_u64
        .checked_mul(bytes_per_pixel)
        .ok_or(Failure::new("EINVAL", "image dimensions overflow"))?;
    let raw_len =
        usize::try_from(raw_bytes).map_err(|_| Failure::new("EINVAL", "image size overflow"))?;
    let rgba_len =
        usize::try_from(rgba_bytes).map_err(|_| Failure::new("EINVAL", "image size overflow"))?;

    let max_decoded = if compressed {
        limits.max_payload_bytes
    } else {
        limits.max_payload_bytes.min(raw_len)
    };
    let decoded = decode_base64(data, max_decoded)
        .map_err(|_| Failure::new("EINVAL", "invalid base64 image payload"))?;
    let raw = if compressed {
        inflate_zlib(&decoded, raw_len)
            .map_err(|_| Failure::new("EINVAL", "invalid compressed image data"))?
    } else {
        decoded
    };
    if raw.len() != raw_len {
        return Err(Failure::new("EINVAL", "image data length mismatch"));
    }

    let pixels = if format == 24 {
        let mut output = Vec::new();
        output
            .try_reserve_exact(rgba_len)
            .map_err(|_| Failure::new("ENOSPC", "out of memory"))?;
        for pixel in raw.as_chunks::<3>().0 {
            output.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
        }
        output
    } else {
        raw
    };

    RgbaImage::new(width, height, pixels)
        .map_err(|_| Failure::new("EINVAL", "invalid image dimensions"))
}
