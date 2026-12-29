// SPDX-License-Identifier: GPL-3.0-or-later

//! Public store payload/placement types, animation quotas and internal state.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::Cell;

use crate::types::RgbaImage;

/// A protocol payload to route through [`crate::GraphicsStore::handle`].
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

/// Placement metadata from kitty options (`U`, `C`, `P/Q/H/V`, `w/h`, `N`).
///
/// Unicode placeholder rendering (`U+10EEEE` + row/column diacritics + color
/// encoded image id) is a cell-grid/renderer responsibility; the store only
/// records the virtual placement flag and geometry metadata here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlacementMeta {
    /// `U=1`: the placement is a virtual Unicode placeholder placement.
    pub unicode_placeholder: bool,
    /// `C=1`: the cursor must not move after placing this image.
    pub no_cursor_move: bool,
    /// Parent `(image_id, placement_id)` for a relative placement.
    pub parent: Option<(u32, u32)>,
    /// `H`: horizontal cell offset from the parent placement.
    pub h_offset: i32,
    /// `V`: vertical cell offset from the parent placement.
    pub v_offset: i32,
    /// `x`: source rectangle left edge in pixels.
    pub source_x: i32,
    /// `y`: source rectangle top edge in pixels.
    pub source_y: i32,
    /// `w`: source rectangle width in pixels, 0 when unspecified.
    pub source_width: u32,
    /// `h`: source rectangle height in pixels, 0 when unspecified.
    pub source_height: u32,
    /// `N` bit 0: transient usage hint.
    pub transient: bool,
}

/// The result of handling one graphics payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphicsOutcome {
    /// Whether any image, placement or reply output changed.
    pub changed: bool,
    /// Protocol replies to send to the client.
    pub replies: Vec<Vec<u8>>,
}

/// Deterministic animation quotas enforced by [`crate::GraphicsStore`].
///
/// These are separate from [`crate::Limits`] so existing image/placement
/// quotas keep their documented layout. Zero values reject the corresponding
/// resource without panicking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimationLimits {
    /// Maximum frames per animated image, including the root frame.
    pub max_frames: usize,
    /// Maximum total frames retained across all images in the store.
    pub max_total_frames: usize,
    /// Maximum total decoded bytes of non-root animation frames in the store.
    pub max_animation_bytes: usize,
    /// Maximum sum of positive frame gaps for one animation in milliseconds.
    pub max_duration_ms: u64,
    /// Maximum single positive frame gap in milliseconds.
    pub max_frame_gap_ms: u32,
    /// Maximum relative placement chain depth.
    pub max_relative_depth: usize,
}

impl Default for AnimationLimits {
    fn default() -> Self {
        Self {
            max_frames: 256,
            max_total_frames: 4096,
            max_animation_bytes: 64 * 1024 * 1024,
            max_duration_ms: 600_000,
            max_frame_gap_ms: 60_000,
            max_relative_depth: 32,
        }
    }
}

/// Animation playback state of an image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationState {
    /// Animation playback is stopped.
    Stopped,
    /// Running but stopping at the last frame until more frames arrive (`s=2`).
    Loading,
    /// Running and looping at the last frame (`s=3`).
    Running,
}

/// Parameters for adding or replacing a placement.
pub(super) struct PlacementSpec {
    pub(super) id: Option<u32>,
    pub(super) image_id: u32,
    pub(super) row: u32,
    pub(super) col: u32,
    pub(super) rows: u32,
    pub(super) cols: u32,
    pub(super) x_offset: i32,
    pub(super) y_offset: i32,
    pub(super) z: i32,
    pub(super) meta: PlacementMeta,
}

/// One stored frame; frame number 1 is the root/base frame.
#[derive(Debug)]
pub(super) struct StoredFrame {
    pub(super) image: RgbaImage,
    pub(super) gap_ms: i32,
    pub(super) transient: bool,
}

/// Playback bookkeeping attached to a stored image.
#[derive(Debug)]
pub(super) struct AnimationData {
    pub(super) state: AnimationState,
    pub(super) loops: u32,
    pub(super) loops_remaining: u32,
    pub(super) frame_elapsed_ms: u64,
}

impl Default for AnimationData {
    fn default() -> Self {
        Self {
            state: AnimationState::Stopped,
            loops: 1,
            loops_remaining: 0,
            frame_elapsed_ms: 0,
        }
    }
}

/// A decoded image stored with its frames, byte size and LRU timestamp.
#[derive(Debug)]
pub(super) struct StoredImage {
    pub(super) frames: BTreeMap<u32, StoredFrame>,
    pub(super) current_frame: u32,
    pub(super) bytes: usize,
    pub(super) last_used: Cell<u64>,
    pub(super) animation: AnimationData,
}
