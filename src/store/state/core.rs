// SPDX-License-Identifier: GPL-3.0-or-later

//! `GraphicsStore` state and configuration methods.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::Cell;

use super::super::types::{AnimationLimits, Placement, PlacementMeta, StoredImage};
use crate::error::GraphicsError;
use crate::iterm2::Iterm2Decoder;
use crate::kitty::KittyDecoder;
use crate::types::Limits;

/// A bounded store of decoded images, placements and animation frames.
///
/// The store owns one decoder per stateful protocol (kitty and iTerm2) and
/// applies quota enforcement on every accepted image, animation frame and
/// placement. Decoder and quota errors are recorded in
/// [`GraphicsStore::last_error`] and never panic.
#[derive(Debug)]
pub struct GraphicsStore {
    pub(crate) limits: Limits,
    pub(crate) animation_limits: AnimationLimits,
    pub(crate) cell_width: u32,
    pub(crate) cell_height: u32,
    pub(crate) images: BTreeMap<u32, StoredImage>,
    pub(crate) placements: Vec<Placement>,
    pub(crate) placement_meta: BTreeMap<u32, PlacementMeta>,
    pub(crate) total_image_bytes: usize,
    pub(crate) total_frames: usize,
    pub(crate) animation_bytes: usize,
    pub(crate) tick: Cell<u64>,
    pub(crate) kitty: KittyDecoder,
    pub(crate) iterm2: Iterm2Decoder,
    pub(crate) last_error: Option<GraphicsError>,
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
}
