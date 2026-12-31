// SPDX-License-Identifier: GPL-3.0-or-later

//! Image statistics, removal and LRU eviction helpers.

use super::super::state::GraphicsStore;
use super::super::types::StoredImage;

impl GraphicsStore {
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
    pub(crate) fn remove_image(&mut self, image_id: u32) {
        if let Some(entry) = self.images.remove(&image_id) {
            self.subtract_entry_stats(&entry);
        }
        self.remove_placements_for_image(image_id);
    }

    /// Evicts the least-recently-used image and its placements.
    pub(crate) fn evict_lru_image(&mut self) -> bool {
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
    pub(super) fn allocate_image_id(&self) -> Option<u32> {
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
