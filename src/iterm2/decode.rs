// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 base64 decoding and PNG validation.

use super::format::check_payload_len;
use super::types::{FileParams, PNG_SIGNATURE};
use crate::base64::decode_base64;
use crate::error::GraphicsError;
use crate::png::decode_png;
use crate::types::{Limits, RgbaImage};

pub(super) fn decode_image(
    data: &[u8],
    params: &FileParams,
    limits: &Limits,
) -> Result<RgbaImage, GraphicsError> {
    if params.name_non_png {
        return Err(unsupported_format());
    }
    check_payload_len(data.len(), limits)?;
    let bytes = decode_base64(data, limits.max_payload_bytes)?;
    if bytes.len() > limits.max_payload_bytes {
        return Err(GraphicsError::new(
            "iTerm2 payload exceeds maximum payload bytes",
        ));
    }
    if !bytes.starts_with(&PNG_SIGNATURE) {
        return Err(unsupported_format());
    }
    decode_png(&bytes, limits)
}

fn unsupported_format() -> GraphicsError {
    GraphicsError::new("unsupported iTerm2 image format: only PNG is supported")
}
