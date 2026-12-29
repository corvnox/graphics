// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty image payload decoding (`f=24/32/100`, `o=z`, base64) and `a=t`/`a=T`.

use alloc::vec::Vec;

use super::control::Control;
use super::place::{build_placement, validate_placement_options};
use super::replies::{CommandResult, Failure};
use super::types::KittyAction;
use crate::base64::decode_base64;
use crate::error::GraphicsError;
use crate::png::decode_png;
use crate::types::{Limits, RgbaImage};
use crate::zlib::inflate_zlib;

/// Validates the transmission medium: only direct (`t=d`/omitted) is allowed.
pub(super) fn check_medium(control: &Control) -> Result<(), Failure> {
    match control.medium {
        None | Some(b'd') => Ok(()),
        Some(_) => Err(Failure::new("EBADF", "unsupported transmission medium")),
    }
}

/// Decodes a transmit, frame or query command's image data.
pub(super) fn decode_kitty_image(
    control: &Control,
    data: &[u8],
    limits: &Limits,
) -> Result<RgbaImage, Failure> {
    check_medium(control)?;
    let compressed = match control.compression {
        None => None,
        Some(b'z') => Some(true),
        Some(_) => return Err(Failure::new("EINVAL", "unsupported compression")),
    };
    let format = control.format.unwrap_or(32);

    if data.is_empty() {
        return Err(Failure::new("EINVAL", "empty image payload"));
    }
    if data.len() > limits.max_payload_bytes {
        return Err(Failure::new(
            "ENOSPC",
            "payload exceeds maximum payload bytes",
        ));
    }

    match format {
        24 | 32 => decode_raw_image(control, data, limits, format, compressed == Some(true)),
        100 => decode_png_image(data, limits, compressed == Some(true)),
        _ => Err(Failure::new("EINVAL", "unsupported image format")),
    }
}

/// Decodes raw RGB or RGBA pixel data, optionally zlib-compressed.
fn decode_raw_image(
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

/// Decodes a PNG image, optionally zlib-compressed.
fn decode_png_image(data: &[u8], limits: &Limits, compressed: bool) -> Result<RgbaImage, Failure> {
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

/// Processes `a=t` or `a=T`.
pub(super) fn transmit(
    control: &Control,
    data: &[u8],
    limits: &Limits,
    cell_width: u32,
    cell_height: u32,
    display: bool,
) -> CommandResult {
    let id = control.image_id;
    let image = match decode_kitty_image(control, data, limits) {
        Ok(image) => image,
        Err(failure) => return CommandResult::error(id.unwrap_or(0), failure),
    };
    if display && let Err(failure) = validate_placement_options(control) {
        return CommandResult::error(id.unwrap_or(0), failure);
    }
    let placement = if display {
        Some(build_placement(
            control,
            Some(&image),
            cell_width,
            cell_height,
        ))
    } else {
        None
    };
    CommandResult {
        action: Some(KittyAction::Transmit {
            id,
            image,
            placement,
        }),
        reply: id.map(Ok),
        changed: true,
    }
}
