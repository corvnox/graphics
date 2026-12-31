// SPDX-License-Identifier: GPL-3.0-or-later

//! `GraphicsStore` payload handling, lifecycle and LRU helpers.

use super::super::types::{GraphicsOutcome, GraphicsPayload};
use super::core::GraphicsStore;
use crate::error::GraphicsError;

impl GraphicsStore {
    /// Handles one graphics payload and returns its protocol outcome.
    ///
    /// Kitty payloads are decoded by [`KittyDecoder`] and the resulting
    /// transmit, place, delete, query and animation actions are applied to the
    /// store. iTerm2 payloads are decoded by [`Iterm2Decoder`] and displayed at
    /// the cursor. Sixel payloads are decoded by [`crate::decode_sixel`] and
    /// placed at the cursor. Decoder failures are captured in
    /// [`Self::last_error`].
    pub fn handle(&mut self, payload: GraphicsPayload<'_>) -> GraphicsOutcome {
        self.last_error = None;
        match payload {
            GraphicsPayload::Kitty { payload, row, col } => self.handle_kitty(payload, row, col),
            GraphicsPayload::Iterm2 { payload, row, col } => self.handle_iterm2(payload, row, col),
            GraphicsPayload::Sixel {
                params,
                payload,
                row,
                col,
            } => self.handle_sixel(params, payload, row, col),
        }
    }

    /// Shifts row-anchored placements with terminal scrolling.
    ///
    /// `delta_rows` is positive when content moved down (placements move down)
    /// and negative when content scrolled up (placements move up). Relative
    /// placements shift with their parents because both receive the same
    /// delta. Returns `true` when any placement moved. Placements clipped
    /// off-screen remain stored until deleted or cleared and are clipped by the
    /// renderer.
    pub fn scroll(&mut self, delta_rows: i32) -> bool {
        if delta_rows == 0 || self.placements.is_empty() {
            return false;
        }
        for placement in &mut self.placements {
            placement.row = placement.row.saturating_add(delta_rows);
        }
        true
    }

    /// Removes all images, frames, placements, metadata and decoder state.
    ///
    /// Limits, animation limits and cell size are kept; the LRU tick and the
    /// last error are reset.
    pub fn clear(&mut self) {
        self.images.clear();
        self.placements.clear();
        self.placement_meta.clear();
        self.total_image_bytes = 0;
        self.total_frames = 0;
        self.animation_bytes = 0;
        self.tick.set(0);
        self.kitty.reset();
        self.iterm2.reset();
        self.last_error = None;
    }

    /// Returns the error captured during the most recent [`Self::handle`] call.
    pub fn last_error(&self) -> Option<&GraphicsError> {
        self.last_error.as_ref()
    }

    /// Advances and returns the monotonic LRU tick.
    pub(crate) fn next_tick(&self) -> u64 {
        let tick = self.tick.get().wrapping_add(1);
        self.tick.set(tick);
        tick
    }

    /// Touches an image and returns its dimensions, if it exists.
    pub(crate) fn touch_and_dimensions(&self, id: u32) -> Option<(u32, u32)> {
        let entry = self.images.get(&id)?;
        let tick = self.next_tick();
        entry.last_used.set(tick);
        let frame = entry
            .frames
            .get(&entry.current_frame)
            .or_else(|| entry.frames.get(&1))?;
        Some((frame.image.width, frame.image.height))
    }
}
