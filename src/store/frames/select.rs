// SPDX-License-Identifier: GPL-3.0-or-later

//! Stateless time-based animation frame selection.

use super::super::state::GraphicsStore;
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Deterministically selects the animation frame displayed at `time_ms`.
    ///
    /// This stateless query cycles through all frames with positive gaps
    /// starting from frame 1 at time zero; gapless frames are skipped. It does
    /// not mutate playback state, loop counters or LRU order. Use
    /// [`GraphicsStore::tick_ms`] for stateful stop/loading/loop playback.
    pub fn image_frame(&self, id: u32, time_ms: u64) -> Option<&RgbaImage> {
        let entry = self.images.get(&id)?;
        let first = entry
            .frames
            .get(&1)
            .or_else(|| entry.frames.values().next())?;
        if entry.frames.len() <= 1 {
            return Some(&first.image);
        }
        let cycle = entry
            .frames
            .values()
            .filter(|frame| frame.gap_ms > 0)
            .fold(0u64, |total, frame| {
                total.saturating_add(frame.gap_ms as u64)
            });
        if cycle == 0 {
            return Some(&first.image);
        }
        let mut remaining = time_ms % cycle;
        for frame in entry.frames.values() {
            if frame.gap_ms <= 0 {
                continue;
            }
            let gap = frame.gap_ms as u64;
            if remaining < gap {
                return Some(&frame.image);
            }
            remaining -= gap;
        }
        Some(&first.image)
    }
}
