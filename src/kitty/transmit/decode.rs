// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty image payload format dispatch.

use super::super::control::Control;
use super::super::replies::Failure;
use super::png_image::decode_png_image;
use super::raw::decode_raw_image;
use crate::types::{Limits, RgbaImage};

/// Validates the transmission medium: only direct (`t=d`/omitted) is allowed.
pub(crate) fn check_medium(control: &Control) -> Result<(), Failure> {
    match control.medium {
        None | Some(b'd') => Ok(()),
        Some(_) => Err(Failure::new("EBADF", "unsupported transmission medium")),
    }
}

/// Decodes a transmit, frame or query command's image data.
pub(crate) fn decode_kitty_image(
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
