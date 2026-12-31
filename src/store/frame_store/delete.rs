// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame deletion (`d=f`/`F`).

use alloc::vec::Vec;

use super::super::state::GraphicsStore;
use super::super::types::AnimationData;

impl GraphicsStore {
    /// Removes all non-root animation frames of an image (`d=f`/`F`).
    pub(crate) fn delete_animation_frames(&mut self, image_id: u32) -> bool {
        let Some(entry) = self.images.get_mut(&image_id) else {
            return false;
        };
        let keys: Vec<u32> = entry
            .frames
            .keys()
            .copied()
            .filter(|number| *number != 1)
            .collect();
        if keys.is_empty() {
            return false;
        }
        let mut removed_bytes = 0usize;
        let mut removed_frames = 0usize;
        for key in keys {
            if let Some(frame) = entry.frames.remove(&key) {
                removed_bytes = removed_bytes.saturating_add(frame.image.pixels.len());
                removed_frames += 1;
            }
        }
        entry.bytes = entry.bytes.saturating_sub(removed_bytes);
        entry.current_frame = 1;
        entry.animation = AnimationData::default();
        self.total_image_bytes = self.total_image_bytes.saturating_sub(removed_bytes);
        self.total_frames = self.total_frames.saturating_sub(removed_frames);
        self.animation_bytes = self.animation_bytes.saturating_sub(removed_bytes);
        true
    }
}
