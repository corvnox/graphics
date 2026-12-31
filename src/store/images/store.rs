// SPDX-License-Identifier: GPL-3.0-or-later

//! Image insertion and replacement with quota eviction.

use alloc::collections::BTreeMap;
use core::cell::Cell;

use super::super::state::GraphicsStore;
use super::super::types::{AnimationData, StoredFrame, StoredImage};
use crate::error::GraphicsError;
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Validates and stores an image, evicting LRU images as needed.
    pub(crate) fn store_image(
        &mut self,
        requested_id: Option<u32>,
        image: RgbaImage,
    ) -> Result<u32, GraphicsError> {
        if image.width == 0 || image.height == 0 {
            return Err(GraphicsError::new("image dimensions must be non-zero"));
        }
        if image.width > self.limits.max_dimension || image.height > self.limits.max_dimension {
            return Err(GraphicsError::new(
                "image dimensions exceed maximum dimension",
            ));
        }
        let bytes = image.pixels.len();
        if bytes > self.limits.max_image_bytes {
            return Err(GraphicsError::new("image exceeds maximum image bytes"));
        }
        if self.limits.max_images == 0 {
            return Err(GraphicsError::new("image store is full"));
        }

        let id = match requested_id {
            Some(id) if id != 0 => id,
            _ => self
                .allocate_image_id()
                .ok_or_else(|| GraphicsError::new("no free image id"))?,
        };

        // Replacing an existing image frees its old bytes and frames while
        // retaining its placements, which now refer to the replacement image.
        if let Some(old) = self.discard_image_entry(id) {
            self.subtract_entry_stats(&old);
        }

        while self.images.len() >= self.limits.max_images
            || self
                .total_image_bytes
                .checked_add(bytes)
                .is_none_or(|total| total > self.limits.max_image_bytes)
            || self.total_frames >= self.animation_limits.max_total_frames
        {
            if !self.evict_lru_image() {
                return Err(GraphicsError::new("image store is full"));
            }
        }

        let tick = self.next_tick();
        let mut frames = BTreeMap::new();
        frames.insert(
            1,
            StoredFrame {
                image,
                gap_ms: 0,
                transient: false,
            },
        );
        self.images.insert(
            id,
            StoredImage {
                frames,
                current_frame: 1,
                bytes,
                last_used: Cell::new(tick),
                animation: AnimationData::default(),
            },
        );
        self.total_image_bytes = self.total_image_bytes.saturating_add(bytes);
        self.total_frames = self.total_frames.saturating_add(1);
        Ok(id)
    }
}
