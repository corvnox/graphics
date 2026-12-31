// SPDX-License-Identifier: GPL-3.0-or-later

//! Error, limits and RGBA image validation tests.

use corvnox_graphics::{GraphicsError, Limits, RgbaImage};

#[test]
pub(super) fn error_new_message_display_and_traits() {
    let error = GraphicsError::new("boom");
    assert_eq!(error.message(), "boom");
    assert_eq!(error.to_string(), "boom");
    assert_eq!(error.clone(), error);

    let debug = format!("{error:?}");
    assert!(debug.contains("boom"));

    let owned = GraphicsError::new(String::from("owned"));
    assert_eq!(owned, GraphicsError::new("owned"));
    assert_ne!(owned, error);

    fn assert_error<E: core::error::Error + Send + Sync + 'static>() {}
    assert_error::<GraphicsError>();
}

#[test]
pub(super) fn limits_defaults_match_documented_quotas() {
    let limits = Limits::default();
    assert_eq!(limits.max_image_bytes, 64 * 1024 * 1024);
    assert_eq!(limits.max_dimension, 8192);
    assert_eq!(limits.max_images, 256);
    assert_eq!(limits.max_placements, 1024);
    assert_eq!(limits.max_payload_bytes, 16 * 1024 * 1024);
    assert_eq!(limits, limits);
}

#[test]
pub(super) fn rgba_image_accepts_exact_buffer() {
    let pixels = vec![0x10, 0x20, 0x30, 0xFF, 0x40, 0x50, 0x60, 0x80];
    let image = RgbaImage::new(2, 1, pixels.clone()).expect("valid pixels");
    assert_eq!(image.width, 2);
    assert_eq!(image.height, 1);
    assert_eq!(image.pixels, pixels);
    assert_eq!(image.clone(), image);
}

#[test]
pub(super) fn rgba_image_rejects_bad_lengths_zero_dims_and_overflow() {
    assert!(RgbaImage::new(1, 1, Vec::new()).is_err());
    assert!(RgbaImage::new(1, 1, vec![0; 3]).is_err());
    assert!(RgbaImage::new(1, 1, vec![0; 5]).is_err());
    assert!(RgbaImage::new(0, 4, vec![0; 16]).is_err());
    assert!(RgbaImage::new(4, 0, vec![0; 16]).is_err());
    assert!(RgbaImage::new(0, 0, Vec::new()).is_err());
    assert!(RgbaImage::new(u32::MAX, u32::MAX, Vec::new()).is_err());
}
