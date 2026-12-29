// SPDX-License-Identifier: GPL-3.0-or-later

//! `GraphicsStore` state, constructors and read-only accessors.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::Cell;

use super::types::{
    AnimationLimits, AnimationState, GraphicsOutcome, GraphicsPayload, Placement, PlacementMeta,
    StoredImage,
};
use crate::error::GraphicsError;
use crate::iterm2::Iterm2Decoder;
use crate::kitty::KittyDecoder;
use crate::types::{Limits, RgbaImage};

/// A bounded store of decoded images, placements and animation frames.
///
/// The store owns one decoder per stateful protocol (kitty and iTerm2) and
/// applies quota enforcement on every accepted image, animation frame and
/// placement. Decoder and quota errors are recorded in
/// [`GraphicsStore::last_error`] and never panic.
#[derive(Debug)]
pub struct GraphicsStore {
    pub(super) limits: Limits,
    pub(super) animation_limits: AnimationLimits,
    pub(super) cell_width: u32,
    pub(super) cell_height: u32,
    pub(super) images: BTreeMap<u32, StoredImage>,
    pub(super) placements: Vec<Placement>,
    pub(super) placement_meta: BTreeMap<u32, PlacementMeta>,
    pub(super) total_image_bytes: usize,
    pub(super) total_frames: usize,
    pub(super) animation_bytes: usize,
    pub(super) tick: Cell<u64>,
    pub(super) kitty: KittyDecoder,
    pub(super) iterm2: Iterm2Decoder,
    pub(super) last_error: Option<GraphicsError>,
}

impl GraphicsStore {
    /// Creates an empty store with the given limits and an 8x16 cell size.
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            animation_limits: AnimationLimits::default(),
            cell_width: 8,
            cell_height: 16,
            images: BTreeMap::new(),
            placements: Vec::new(),
            placement_meta: BTreeMap::new(),
            total_image_bytes: 0,
            total_frames: 0,
            animation_bytes: 0,
            tick: Cell::new(0),
            kitty: KittyDecoder::new(),
            iterm2: Iterm2Decoder::new(),
            last_error: None,
        }
    }

    /// Returns the limits configured for this store.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Returns the animation quotas configured for this store.
    pub fn animation_limits(&self) -> AnimationLimits {
        self.animation_limits
    }

    /// Sets animation quotas used for subsequent frame and control actions.
    pub fn set_animation_limits(&mut self, limits: AnimationLimits) {
        self.animation_limits = limits;
    }

    /// Sets the cell size used to derive placement column and row counts.
    ///
    /// Zero values are clamped to 1 so cell-size arithmetic never divides by
    /// zero.
    pub fn set_cell_size(&mut self, width: u32, height: u32) {
        self.cell_width = width.max(1);
        self.cell_height = height.max(1);
    }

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
    pub(super) fn next_tick(&self) -> u64 {
        let tick = self.tick.get().wrapping_add(1);
        self.tick.set(tick);
        tick
    }

    /// Touches an image and returns its dimensions, if it exists.
    pub(super) fn touch_and_dimensions(&self, id: u32) -> Option<(u32, u32)> {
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
