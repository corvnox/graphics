// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoded RGBA image representation.

use alloc::vec::Vec;

use crate::error::GraphicsError;

/// A decoded RGBA image with straight alpha channel ordering (`R`, `G`, `B`, `A`).
///
/// Construction through [`RgbaImage::new`] guarantees that `pixels` contains
/// exactly `width * height * 4` bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaImage {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Packed RGBA pixels, four bytes per pixel in row-major order.
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    /// Creates an RGBA image after validating dimensions and pixel buffer size.
    ///
    /// Width and height must both be non-zero, and `pixels.len()` must equal
    /// `width * height * 4` with no arithmetic overflow. On failure the pixel
    /// buffer is dropped and an error is returned.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, GraphicsError> {
        if width == 0 || height == 0 {
            return Err(GraphicsError::new("image dimensions must be non-zero"));
        }

        let expected_bytes = u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|pixels| pixels.checked_mul(4))
            .and_then(|bytes| usize::try_from(bytes).ok())
            .ok_or_else(|| GraphicsError::new("image dimensions exceed addressable size"))?;

        if pixels.len() != expected_bytes {
            return Err(GraphicsError::new(
                "pixel buffer length does not match width * height * 4",
            ));
        }

        Ok(Self {
            width,
            height,
            pixels,
        })
    }
}
