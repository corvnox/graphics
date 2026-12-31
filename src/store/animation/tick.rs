// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic animation tick entry points.

use alloc::vec::Vec;

use super::super::state::GraphicsStore;
use super::advance::advance_entry;

impl GraphicsStore {
    /// Advances all running animations by `elapsed_ms` without reading a clock.
    ///
    /// Frame selection is deterministic: each frame is shown for its stored
    /// gap; gapless frames (or the root frame with gap zero) are skipped
    /// immediately. Loading mode (`s=2`) stops at the last frame, while normal
    /// mode (`s=3`) loops according to the loop count. Per-call transition work
    /// is bounded per image. Returns `true` when any displayed frame changed.
    pub fn tick_ms(&mut self, elapsed_ms: u64) -> bool {
        if elapsed_ms == 0 {
            return false;
        }
        let ids: Vec<u32> = self.images.keys().copied().collect();
        let mut changed = false;
        for id in ids {
            if let Some(entry) = self.images.get_mut(&id)
                && advance_entry(entry, elapsed_ms)
            {
                changed = true;
            }
        }
        changed
    }

    /// Alias for [`GraphicsStore::tick_ms`].
    pub fn advance_animation(&mut self, elapsed_ms: u64) -> bool {
        self.tick_ms(elapsed_ms)
    }
}
