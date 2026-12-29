// SPDX-License-Identifier: GPL-3.0-or-later

//! Image insertion, replacement, accounting and LRU eviction.

use alloc::collections::BTreeMap;
use core::cell::Cell;

use super::state::GraphicsStore;
use super::types::{AnimationData, StoredFrame, StoredImage};
use crate::error::GraphicsError;
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Validates and stores an image, evicting LRU images as needed.
    pub(super) fn store_image(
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

    /// Removes an image entry without removing its placements (replacement).
    pub(super) fn discard_image_entry(&mut self, id: u32) -> Option<StoredImage> {
        self.images.remove(&id)
    }

    /// Subtracts a discarded entry's byte/frame accounting from the totals.
    pub(super) fn subtract_entry_stats(&mut self, entry: &StoredImage) {
        self.total_image_bytes = self.total_image_bytes.saturating_sub(entry.bytes);
        self.total_frames = self.total_frames.saturating_sub(entry.frames.len());
        self.animation_bytes = self
            .animation_bytes
            .saturating_sub(entry_animation_bytes(entry));
    }

    /// Removes an image, its frames and every placement that references it.
    pub(super) fn remove_image(&mut self, image_id: u32) {
        if let Some(entry) = self.images.remove(&image_id) {
            self.subtract_entry_stats(&entry);
        }
        self.remove_placements_for_image(image_id);
    }

    /// Evicts the least-recently-used image and its placements.
    pub(super) fn evict_lru_image(&mut self) -> bool {
        let victim = self
            .images
            .iter()
            .min_by_key(|entry| (entry.1.last_used.get(), *entry.0))
            .map(|entry| *entry.0);
        let Some(victim) = victim else {
            return false;
        };
        self.remove_image(victim);
        true
    }

    /// Returns the first unused positive image identifier.
    fn allocate_image_id(&self) -> Option<u32> {
        let mut id = 1u32;
        loop {
            if !self.images.contains_key(&id) {
                return Some(id);
            }
            id = id.checked_add(1)?;
        }
    }
}

/// Sums decoded bytes of non-root frames in an entry.
pub(super) fn entry_animation_bytes(entry: &StoredImage) -> usize {
    entry
        .frames
        .iter()
        .filter(|(number, _)| **number != 1)
        .map(|(_, frame)| frame.image.pixels.len())
        .sum()
}
