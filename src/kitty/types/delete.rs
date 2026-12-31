// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty delete selector type.

/// A delete command selector from an `a=d` action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KittyDelete {
    /// Delete all images, their stored data and all placements (`d=A`).
    All,
    /// Delete all placements without freeing stored image data (`d=a`).
    AllPlacements,
    /// Delete the image with the given id and its placements (`d=i`/`I`).
    Image(u32),
    /// Delete a single placement with the given placement id.
    Placement(u32),
    /// Delete placements intersecting the 0-based cell `(row, col)`,
    /// optionally restricted to a z-index (`d=p/P/q/Q` with coordinates).
    Cell {
        /// 0-based cell row.
        row: i32,
        /// 0-based cell column.
        col: i32,
        /// Optional z-index filter.
        z: Option<i32>,
    },
    /// Delete placements intersecting the cursor cell (`d=c`/`C`).
    Cursor,
    /// Delete all placements intersecting column `col` (`d=x`/`X`).
    Column(i32),
    /// Delete all placements intersecting row `row` (`d=y`/`Y`).
    Row(i32),
    /// Delete all images with ids in the inclusive range `start..=end` (`d=r/R`).
    Range {
        /// Inclusive lower image id bound.
        start: u32,
        /// Inclusive upper image id bound.
        end: u32,
    },
    /// Delete non-root animation frames of an image (`d=f`/`F`).
    Frames(u32),
    /// A delete selector that is not supported by this decoder.
    Ignore,
}
