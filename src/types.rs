// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared graphics limits and decoded image representation.

use alloc::vec::Vec;

use crate::error::GraphicsError;

/// Resource limits enforced by graphics decoders and stores.
///
/// The defaults match the Corvnox Terminal graphics quota policy: 64 MiB of
/// decoded image data, an 8192-pixel maximum dimension, 256 stored images, 1024
/// placements and a 16 MiB payload cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum total decoded image bytes retained in a session.
    pub max_image_bytes: usize,
    /// Maximum width or height of a decoded image in pixels.
    pub max_dimension: u32,
    /// Maximum number of images retained in a store.
    pub max_images: usize,
    /// Maximum number of active placements.
    pub max_placements: usize,
    /// Maximum size of a single encoded payload in bytes.
    pub max_payload_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_image_bytes: 64 * 1024 * 1024,
            max_dimension: 8192,
            max_images: 256,
            max_placements: 1024,
            max_payload_bytes: 16 * 1024 * 1024,
        }
    }
}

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

#[cfg(test)]
mod tests {
    use super::{Limits, RgbaImage};
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn default_limits_match_policy() {
        let limits = Limits::default();
        assert_eq!(limits.max_image_bytes, 64 * 1024 * 1024);
        assert_eq!(limits.max_dimension, 8192);
        assert_eq!(limits.max_images, 256);
        assert_eq!(limits.max_placements, 1024);
        assert_eq!(limits.max_payload_bytes, 16 * 1024 * 1024);
    }

    #[test]
    fn accepts_valid_image() {
        let pixels = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let image = RgbaImage::new(2, 1, pixels.clone()).expect("valid image");
        assert_eq!(image.width, 2);
        assert_eq!(image.height, 1);
        assert_eq!(image.pixels, pixels);
    }

    #[test]
    fn rejects_mismatched_buffer() {
        assert!(RgbaImage::new(2, 2, vec![0; 15]).is_err());
        assert!(RgbaImage::new(2, 2, vec![0; 17]).is_err());
    }

    #[test]
    fn rejects_zero_dimensions() {
        assert!(RgbaImage::new(0, 1, Vec::new()).is_err());
        assert!(RgbaImage::new(1, 0, Vec::new()).is_err());
        assert!(RgbaImage::new(0, 0, Vec::new()).is_err());
    }

    #[test]
    fn rejects_dimension_overflow() {
        assert!(RgbaImage::new(u32::MAX, u32::MAX, Vec::new()).is_err());
    }
}
