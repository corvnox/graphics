// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement and placement metadata types.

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

/// Parameters for adding or replacing a placement.
pub(crate) struct PlacementSpec {
    pub(crate) id: Option<u32>,
    pub(crate) image_id: u32,
    pub(crate) row: u32,
    pub(crate) col: u32,
    pub(crate) rows: u32,
    pub(crate) cols: u32,
    pub(crate) x_offset: i32,
    pub(crate) y_offset: i32,
    pub(crate) z: i32,
    pub(crate) meta: PlacementMeta,
}
