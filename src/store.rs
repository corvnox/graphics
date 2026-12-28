// SPDX-License-Identifier: GPL-3.0-or-later

//! Stateful graphics image and placement store.
//!
//! [`GraphicsStore`] routes iTerm2, sixel and kitty graphics payloads through
//! the crate's bounded decoders and retains decoded images and placements under
//! explicit image, byte and placement quotas. Images are evicted least-recently
//! used with their placements when a quota is exceeded.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use crate::error::GraphicsError;
use crate::iterm2::{Iterm2Action, Iterm2Decoder};
use crate::kitty::{KittyAction, KittyDecoder, KittyDelete};
use crate::sixel::decode_sixel;
use crate::types::{Limits, RgbaImage};

/// A protocol payload to route through [`GraphicsStore::handle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsPayload<'a> {
    /// An iTerm2 OSC 1337 payload after the `1337;` prefix.
    Iterm2 {
        /// Raw OSC 1337 payload bytes.
        payload: &'a [u8],
        /// Cursor row where the image is placed.
        row: u32,
        /// Cursor column where the image is placed.
        col: u32,
    },
    /// A sixel payload with its DECSIXEL `[P1, P2, P3]` parameters.
    Sixel {
        /// DECSIXEL introducer parameters.
        params: [u32; 3],
        /// Raw sixel payload bytes.
        payload: &'a [u8],
        /// Cursor row where the image is placed.
        row: u32,
        /// Cursor column where the image is placed.
        col: u32,
    },
    /// A kitty graphics payload (the bytes after the APC introducer).
    Kitty {
        /// Raw kitty graphics payload bytes.
        payload: &'a [u8],
        /// Cursor row where the image is placed.
        row: u32,
        /// Cursor column where the image is placed.
        col: u32,
    },
}

/// A placement of a stored image in the terminal grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    /// Placement identifier, unique across active placements.
    pub id: u32,
    /// Identifier of the placed image.
    pub image_id: u32,
    /// Starting row in terminal cells.
    pub row: i32,
    /// Starting column in terminal cells.
    pub col: i32,
    /// Height in terminal cells.
    pub rows: u32,
    /// Width in terminal cells.
    pub cols: u32,
    /// Horizontal pixel offset within the first cell.
    pub x_offset: i32,
    /// Vertical pixel offset within the first cell.
    pub y_offset: i32,
    /// Vertical stacking order.
    pub z: i32,
}

/// The result of handling one graphics payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphicsOutcome {
    /// Whether any image, placement or reply output changed.
    pub changed: bool,
    /// Protocol replies to send to the client.
    pub replies: Vec<Vec<u8>>,
}

/// A decoded image stored alongside its byte size and LRU timestamp.
#[derive(Debug)]
struct StoredImage {
    image: RgbaImage,
    bytes: usize,
    last_used: Cell<u64>,
}

/// Parameters for adding or replacing a placement.
struct PlacementSpec {
    id: Option<u32>,
    image_id: u32,
    row: u32,
    col: u32,
    rows: u32,
    cols: u32,
    x_offset: i32,
    y_offset: i32,
    z: i32,
}

/// A bounded store of decoded images and their placements.
///
/// The store owns one decoder per stateful protocol (kitty and iTerm2) and
/// applies quota enforcement on every accepted image and placement. Decoder
/// and quota errors are recorded in [`GraphicsStore::last_error`] and never
/// panic.
#[derive(Debug)]
pub struct GraphicsStore {
    limits: Limits,
    cell_width: u32,
    cell_height: u32,
    images: BTreeMap<u32, StoredImage>,
    placements: Vec<Placement>,
    total_image_bytes: usize,
    tick: Cell<u64>,
    kitty: KittyDecoder,
    iterm2: Iterm2Decoder,
    last_error: Option<GraphicsError>,
}

impl GraphicsStore {
    /// Creates an empty store with the given limits and an 8x16 cell size.
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            cell_width: 8,
            cell_height: 16,
            images: BTreeMap::new(),
            placements: Vec::new(),
            total_image_bytes: 0,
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
    /// transmit, place, delete and query actions are applied to the store.
    /// iTerm2 payloads are decoded by [`Iterm2Decoder`] and displayed at the
    /// cursor. Sixel payloads are decoded by [`decode_sixel`] and placed at the
    /// cursor. Decoder failures are captured in [`Self::last_error`].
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

    /// Returns the stored image with the given identifier, if present.
    ///
    /// Reading an image counts as a use for least-recently-used eviction.
    pub fn image(&self, id: u32) -> Option<&RgbaImage> {
        let entry = self.images.get(&id)?;
        let tick = self.next_tick();
        entry.last_used.set(tick);
        Some(&entry.image)
    }

    /// Returns all active placements in insertion order.
    pub fn placements(&self) -> &[Placement] {
        &self.placements
    }

    /// Returns the number of stored images.
    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    /// Returns the number of active placements.
    pub fn placement_count(&self) -> usize {
        self.placements.len()
    }

    /// Returns the total decoded image bytes currently retained.
    pub fn total_image_bytes(&self) -> usize {
        self.total_image_bytes
    }

    /// Shifts row-anchored placements with terminal scrolling.
    ///
    /// `delta_rows` is positive when content moved down (placements move down)
    /// and negative when content scrolled up (placements move up). Returns
    /// `true` when any placement moved. Placements clipped off-screen remain
    /// stored until deleted or cleared and are clipped by the renderer.
    pub fn scroll(&mut self, delta_rows: i32) -> bool {
        if delta_rows == 0 || self.placements.is_empty() {
            return false;
        }
        for placement in &mut self.placements {
            placement.row = placement.row.saturating_add(delta_rows);
        }
        true
    }

    /// Removes all images, placements and pending decoder state.
    ///
    /// Limits, cell size and the last error are reset as well.
    pub fn clear(&mut self) {
        self.images.clear();
        self.placements.clear();
        self.total_image_bytes = 0;
        self.tick.set(0);
        self.kitty.reset();
        self.iterm2.reset();
        self.last_error = None;
    }

    /// Returns the error captured during the most recent [`Self::handle`] call.
    pub fn last_error(&self) -> Option<&GraphicsError> {
        self.last_error.as_ref()
    }

    /// Routes and applies a kitty graphics payload.
    fn handle_kitty(&mut self, payload: &[u8], row: u32, col: u32) -> GraphicsOutcome {
        let limits = self.limits;
        let cell_width = self.cell_width;
        let cell_height = self.cell_height;
        let kitty_outcome = self.kitty.handle(payload, &limits, cell_width, cell_height);

        let mut replies = kitty_outcome.replies;
        let mut changed = false;
        if let Some(reply) = replies.iter().find(|reply| is_error_reply(reply)) {
            self.last_error = Some(kitty_error_from_reply(reply));
        }

        for action in kitty_outcome.actions {
            match action {
                KittyAction::Transmit {
                    id,
                    image,
                    placement,
                } => {
                    let width = image.width;
                    let height = image.height;
                    match self.store_image(id, image) {
                        Ok(image_id) => {
                            changed = true;
                            if let Some(placement) = placement {
                                let cols = placement
                                    .cols
                                    .unwrap_or_else(|| cells_for(width, self.cell_width));
                                let rows = placement
                                    .rows
                                    .unwrap_or_else(|| cells_for(height, self.cell_height));
                                let result = self.add_placement(PlacementSpec {
                                    id: placement.id,
                                    image_id,
                                    row,
                                    col,
                                    rows,
                                    cols,
                                    x_offset: placement.x_pixel,
                                    y_offset: placement.y_pixel,
                                    z: placement.z,
                                });
                                if let Err(error) = result {
                                    let error_id = id.unwrap_or(image_id);
                                    replace_ok_reply(
                                        &mut replies,
                                        error_id,
                                        "ENOSPC",
                                        error.message(),
                                    );
                                    self.last_error = Some(error);
                                }
                            }
                        }
                        Err(error) => {
                            let error_id = id.unwrap_or(0);
                            replace_ok_reply(&mut replies, error_id, "ENOSPC", error.message());
                            self.last_error = Some(error);
                        }
                    }
                }
                KittyAction::Place {
                    image_id,
                    placement,
                } => match self.touch_and_dimensions(image_id) {
                    Some((width, height)) => {
                        let cols = placement
                            .cols
                            .unwrap_or_else(|| cells_for(width, self.cell_width));
                        let rows = placement
                            .rows
                            .unwrap_or_else(|| cells_for(height, self.cell_height));
                        let result = self.add_placement(PlacementSpec {
                            id: placement.id,
                            image_id,
                            row,
                            col,
                            rows,
                            cols,
                            x_offset: placement.x_pixel,
                            y_offset: placement.y_pixel,
                            z: placement.z,
                        });
                        match result {
                            Ok(()) => changed = true,
                            Err(error) => {
                                replace_ok_reply(&mut replies, image_id, "ENOSPC", error.message());
                                self.last_error = Some(error);
                            }
                        }
                    }
                    None => {
                        let error = GraphicsError::new("kitty image not found");
                        replace_ok_reply(&mut replies, image_id, "ENOENT", error.message());
                        self.last_error = Some(error);
                    }
                },
                KittyAction::Delete(deletion) => {
                    if self.apply_delete(deletion) {
                        changed = true;
                    }
                }
                KittyAction::Query { .. } => {}
            }
        }

        let changed = changed || !replies.is_empty();
        GraphicsOutcome { changed, replies }
    }

    /// Routes and applies an iTerm2 payload.
    fn handle_iterm2(&mut self, payload: &[u8], row: u32, col: u32) -> GraphicsOutcome {
        let limits = self.limits;
        let cell_width = self.cell_width;
        let cell_height = self.cell_height;
        let action = match self
            .iterm2
            .handle(payload, &limits, cell_width, cell_height)
        {
            Ok(action) => action,
            Err(error) => {
                self.last_error = Some(error);
                return GraphicsOutcome::default();
            }
        };

        let Some(action) = action else {
            return GraphicsOutcome::default();
        };
        match action {
            Iterm2Action::Ignore => GraphicsOutcome::default(),
            Iterm2Action::Display { image, cols, rows } => {
                self.display_image(image, row, col, cols, rows)
            }
        }
    }

    /// Routes and applies a sixel payload.
    fn handle_sixel(
        &mut self,
        params: [u32; 3],
        payload: &[u8],
        row: u32,
        col: u32,
    ) -> GraphicsOutcome {
        let limits = self.limits;
        match decode_sixel(params, payload, &limits) {
            Ok(image) => self.display_image(image, row, col, None, None),
            Err(error) => {
                self.last_error = Some(error);
                GraphicsOutcome::default()
            }
        }
    }

    /// Stores a decoded image and places it at the cursor.
    fn display_image(
        &mut self,
        image: RgbaImage,
        row: u32,
        col: u32,
        cols: Option<u32>,
        rows: Option<u32>,
    ) -> GraphicsOutcome {
        let width = image.width;
        let height = image.height;
        let image_id = match self.store_image(None, image) {
            Ok(image_id) => image_id,
            Err(error) => {
                self.last_error = Some(error);
                return GraphicsOutcome::default();
            }
        };

        let cols = cols.unwrap_or_else(|| cells_for(width, self.cell_width));
        let rows = rows.unwrap_or_else(|| cells_for(height, self.cell_height));
        let result = self.add_placement(PlacementSpec {
            id: None,
            image_id,
            row,
            col,
            rows,
            cols,
            x_offset: 0,
            y_offset: 0,
            z: 0,
        });
        if let Err(error) = result {
            self.last_error = Some(error);
        }
        GraphicsOutcome {
            changed: true,
            replies: Vec::new(),
        }
    }

    /// Applies a kitty delete selector and reports whether the scene changed.
    fn apply_delete(&mut self, deletion: KittyDelete) -> bool {
        match deletion {
            KittyDelete::All => {
                let changed = !self.images.is_empty() || !self.placements.is_empty();
                self.images.clear();
                self.placements.clear();
                self.total_image_bytes = 0;
                changed
            }
            KittyDelete::AllPlacements => {
                let changed = !self.placements.is_empty();
                self.placements.clear();
                changed
            }
            KittyDelete::Image(image_id) => {
                let had_image = self.images.contains_key(&image_id);
                let before = self.placements.len();
                self.remove_image(image_id);
                let removed_placements = self.placements.len() != before;
                had_image || removed_placements
            }
            KittyDelete::Placement(placement_id) => {
                let before = self.placements.len();
                self.placements
                    .retain(|placement| placement.id != placement_id);
                self.placements.len() != before
            }
            KittyDelete::Ignore => false,
        }
    }

    /// Validates and stores an image, evicting LRU images as needed.
    fn store_image(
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

        // Replacing an existing image frees its old bytes while retaining its
        // placements, which now refer to the replacement image.
        if let Some(old) = self.images.remove(&id) {
            self.total_image_bytes = self.total_image_bytes.saturating_sub(old.bytes);
        }

        while self.images.len() >= self.limits.max_images
            || self
                .total_image_bytes
                .checked_add(bytes)
                .is_none_or(|total| total > self.limits.max_image_bytes)
        {
            if !self.evict_lru_image() {
                return Err(GraphicsError::new("image store is full"));
            }
        }

        let tick = self.next_tick();
        self.images.insert(
            id,
            StoredImage {
                image,
                bytes,
                last_used: Cell::new(tick),
            },
        );
        self.total_image_bytes = self.total_image_bytes.saturating_add(bytes);
        Ok(id)
    }

    /// Removes an image and every placement that references it.
    fn remove_image(&mut self, image_id: u32) {
        if let Some(entry) = self.images.remove(&image_id) {
            self.total_image_bytes = self.total_image_bytes.saturating_sub(entry.bytes);
        }
        self.placements
            .retain(|placement| placement.image_id != image_id);
    }

    /// Evicts the least-recently-used image and its placements.
    fn evict_lru_image(&mut self) -> bool {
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

    /// Adds a placement, replacing an existing placement with the same id and
    /// evicting the oldest placement when the placement quota is reached.
    fn add_placement(&mut self, spec: PlacementSpec) -> Result<(), GraphicsError> {
        if self.limits.max_placements == 0 {
            return Err(GraphicsError::new("placement quota exceeded"));
        }

        let row = i32::try_from(spec.row).unwrap_or(i32::MAX);
        let col = i32::try_from(spec.col).unwrap_or(i32::MAX);
        let rows = spec.rows.max(1);
        let cols = spec.cols.max(1);

        let (id, existing_index) = match spec.id {
            Some(id) if id != 0 => {
                let index = self
                    .placements
                    .iter()
                    .position(|placement| placement.id == id);
                (id, index)
            }
            _ => {
                let id = self
                    .allocate_placement_id()
                    .ok_or_else(|| GraphicsError::new("no free placement id"))?;
                (id, None)
            }
        };

        let placement = Placement {
            id,
            image_id: spec.image_id,
            row,
            col,
            rows,
            cols,
            x_offset: spec.x_offset,
            y_offset: spec.y_offset,
            z: spec.z,
        };

        if let Some(index) = existing_index {
            self.placements.remove(index);
            self.placements.push(placement);
            return Ok(());
        }

        while self.placements.len() >= self.limits.max_placements {
            self.placements.remove(0);
        }
        self.placements.push(placement);
        Ok(())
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

    /// Returns the first unused positive placement identifier.
    fn allocate_placement_id(&self) -> Option<u32> {
        let mut id = 1u32;
        loop {
            if !self.placements.iter().any(|placement| placement.id == id) {
                return Some(id);
            }
            id = id.checked_add(1)?;
        }
    }

    /// Advances and returns the monotonic LRU tick.
    fn next_tick(&self) -> u64 {
        let tick = self.tick.get().wrapping_add(1);
        self.tick.set(tick);
        tick
    }

    /// Touches an image and returns its dimensions, if it exists.
    fn touch_and_dimensions(&self, id: u32) -> Option<(u32, u32)> {
        let entry = self.images.get(&id)?;
        let tick = self.next_tick();
        entry.last_used.set(tick);
        Some((entry.image.width, entry.image.height))
    }
}

/// Converts a pixel size to a cell count, rounding up and clamping to at least 1.
fn cells_for(pixels: u32, cell: u32) -> u32 {
    let pixels = u64::from(pixels);
    let cell = u64::from(cell.max(1));
    let cells = pixels.div_ceil(cell).max(1);
    u32::try_from(cells).unwrap_or(u32::MAX)
}

/// Returns true when a kitty reply is an error reply.
fn is_error_reply(reply: &[u8]) -> bool {
    reply.windows(2).any(|window| window == b";E")
}

/// Returns true when a kitty reply is an `OK` reply.
fn is_ok_reply(reply: &[u8]) -> bool {
    reply.windows(3).any(|window| window == b";OK")
}

/// Builds a [`GraphicsError`] from a kitty error reply.
fn kitty_error_from_reply(reply: &[u8]) -> GraphicsError {
    let text = String::from_utf8_lossy(reply);
    GraphicsError::new(format!("kitty graphics command failed: {text}"))
}

/// Replaces the last `OK` reply with an error reply after a store rejection.
fn replace_ok_reply(replies: &mut [Vec<u8>], id: u32, code: &str, message: &str) {
    if let Some(reply) = replies.iter_mut().rev().find(|reply| is_ok_reply(reply)) {
        *reply = format!("\x1b_Gi={id};E{code}:{message}\x1b\\").into_bytes();
    }
}
