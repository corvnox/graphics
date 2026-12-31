// SPDX-License-Identifier: GPL-3.0-or-later

//! Whole-store, placement-only and image-range delete helpers.

use alloc::vec::Vec;

use super::super::state::GraphicsStore;

impl GraphicsStore {
    pub(super) fn clear_images_report(&mut self) -> bool {
        let changed = !self.images.is_empty()
            || !self.placements.is_empty()
            || !self.placement_meta.is_empty();
        self.images.clear();
        self.placements.clear();
        self.placement_meta.clear();
        self.total_image_bytes = 0;
        self.total_frames = 0;
        self.animation_bytes = 0;
        changed
    }

    pub(super) fn clear_placements_report(&mut self) -> bool {
        let changed = !self.placements.is_empty() || !self.placement_meta.is_empty();
        self.placements.clear();
        self.placement_meta.clear();
        changed
    }

    pub(super) fn remove_image_range(&mut self, start: u32, end: u32) -> bool {
        if start > end {
            return false;
        }
        let ids: Vec<u32> = self.images.range(start..=end).map(|(id, _)| *id).collect();
        let mut changed = false;
        for id in ids {
            changed |= self.remove_image_report(id);
        }
        changed
    }

    /// Removes an image and reports whether anything was removed.
    pub(super) fn remove_image_report(&mut self, image_id: u32) -> bool {
        let had_image = self.images.contains_key(&image_id);
        let before = self.placements.len();
        self.remove_image(image_id);
        had_image || self.placements.len() != before
    }
}
