// SPDX-License-Identifier: GPL-3.0-or-later

//! Resource limits enforced by graphics decoders and stores.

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
