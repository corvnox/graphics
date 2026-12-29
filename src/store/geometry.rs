// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement geometry helpers: cell conversion, intersection and metadata.

use super::types::{Placement, PlacementMeta};
use crate::kitty::KittyPlacementOptions;

/// Converts a pixel size to a cell count, rounding up and clamping to at least 1.
pub(super) fn cells_for(pixels: u32, cell: u32) -> u32 {
    let pixels = u64::from(pixels);
    let cell = u64::from(cell.max(1));
    let cells = pixels.div_ceil(cell).max(1);
    u32::try_from(cells).unwrap_or(u32::MAX)
}

/// Returns true when a placement rectangle contains the given cell.
pub(super) fn placement_intersects_cell(placement: &Placement, row: i32, col: i32) -> bool {
    let top = i64::from(placement.row);
    let left = i64::from(placement.col);
    let bottom = top.saturating_add(i64::from(placement.rows));
    let right = left.saturating_add(i64::from(placement.cols));
    let row = i64::from(row);
    let col = i64::from(col);
    row >= top && row < bottom && col >= left && col < right
}

/// Returns true when a placement contains the given column.
pub(super) fn placement_intersects_column(placement: &Placement, col: i32) -> bool {
    let left = i64::from(placement.col);
    let right = left.saturating_add(i64::from(placement.cols));
    let col = i64::from(col);
    col >= left && col < right
}

/// Returns true when a placement contains the given row.
pub(super) fn placement_intersects_row(placement: &Placement, row: i32) -> bool {
    let top = i64::from(placement.row);
    let bottom = top.saturating_add(i64::from(placement.rows));
    let row = i64::from(row);
    row >= top && row < bottom
}

/// Builds placement metadata from kitty placement options.
pub(super) fn meta_from_options(
    options: KittyPlacementOptions,
    source_x: i32,
    source_y: i32,
) -> PlacementMeta {
    PlacementMeta {
        unicode_placeholder: options.unicode_placeholder,
        no_cursor_move: options.no_cursor_move,
        parent: options.parent_image.zip(options.parent_placement),
        h_offset: options.h_offset,
        v_offset: options.v_offset,
        source_x,
        source_y,
        source_width: options.source_width,
        source_height: options.source_height,
        transient: options.transient,
    }
}
