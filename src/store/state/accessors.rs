// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only `GraphicsStore` accessors.

use super::super::types::{AnimationState, Placement, PlacementMeta};
use super::core::GraphicsStore;
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Returns the currently displayed frame of the image with the given id.
    ///
    /// For static images this is the stored image; for animations it is the
    /// current frame selected by [`Self::tick_ms`] or client control. Reading
    /// counts as a use for least-recently-used eviction.
    pub fn image(&self, id: u32) -> Option<&RgbaImage> {
        let entry = self.images.get(&id)?;
        let tick = self.next_tick();
        entry.last_used.set(tick);
        entry
            .frames
            .get(&entry.current_frame)
            .or_else(|| entry.frames.get(&1))
            .map(|frame| &frame.image)
    }

    /// Returns the current frame of an image without touching its LRU tick.
    pub fn current_frame(&self, id: u32) -> Option<&RgbaImage> {
        let entry = self.images.get(&id)?;
        entry
            .frames
            .get(&entry.current_frame)
            .or_else(|| entry.frames.get(&1))
            .map(|frame| &frame.image)
    }

    /// Returns all active placements in insertion order.
    pub fn placements(&self) -> &[Placement] {
        &self.placements
    }

    /// Returns metadata stored for a placement identifier, if present.
    pub fn placement_meta(&self, placement_id: u32) -> Option<PlacementMeta> {
        self.placement_meta.get(&placement_id).copied()
    }

    /// Returns the number of stored images.
    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    /// Returns the number of active placements.
    pub fn placement_count(&self) -> usize {
        self.placements.len()
    }

    /// Returns the total decoded image bytes currently retained (all frames).
    pub fn total_image_bytes(&self) -> usize {
        self.total_image_bytes
    }

    /// Returns the number of stored frames across all images.
    pub fn total_frame_count(&self) -> usize {
        self.total_frames
    }

    /// Returns the decoded bytes retained in non-root animation frames.
    pub fn total_animation_bytes(&self) -> usize {
        self.animation_bytes
    }

    /// Returns the playback state for an image, if it exists.
    pub fn animation_state(&self, id: u32) -> Option<AnimationState> {
        self.images.get(&id).map(|entry| entry.animation.state)
    }

    /// Returns the 1-based current frame number of an image, if it exists.
    pub fn current_frame_number(&self, id: u32) -> Option<u32> {
        self.images.get(&id).map(|entry| entry.current_frame)
    }

    /// Returns the number of frames stored for an image, if it exists.
    pub fn animation_frame_count(&self, id: u32) -> Option<usize> {
        self.images.get(&id).map(|entry| entry.frames.len())
    }
}
