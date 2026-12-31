// SPDX-License-Identifier: GPL-3.0-or-later

//! Unit tests for shared limits and image validation.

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
