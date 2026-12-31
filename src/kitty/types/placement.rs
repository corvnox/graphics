// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty placement geometry and option types.

/// A resolved kitty image placement.
///
/// Cell counts are derived from the transmitted image size and the current
/// cell dimensions when the client omits `c`/`r` and the image is known, or
/// from the aspect ratio when only one of them is given. Placement and image
/// identifiers use `0` as "unspecified" on the wire and are represented as
/// `None` here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KittyPlacement {
    /// Placement id (`p` key), if non-zero.
    pub id: Option<u32>,
    /// Number of columns to display over (`c` key), if known.
    pub cols: Option<u32>,
    /// Number of rows to display over (`r` key), if known.
    pub rows: Option<u32>,
    /// The `x` control value (source rectangle left edge in pixels).
    pub x: i32,
    /// The `y` control value (source rectangle top edge in pixels).
    pub y: i32,
    /// The `X` control value (pixel offset within the first cell).
    pub x_pixel: i32,
    /// The `Y` control value (pixel offset within the first cell).
    pub y_pixel: i32,
    /// The `z` control value (vertical stacking order).
    pub z: i32,
}

/// Extra placement metadata carried outside [`KittyPlacement`].
///
/// These fields keep the original placement value layout intact while exposing
/// Unicode placeholder, cursor policy, source rectangle and relative placement
/// options to the store and host renderer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KittyPlacementOptions {
    /// `U=1`: placement is a virtual placement for Unicode placeholders
    /// (`U+10EEEE` + diacritics + foreground image id).
    pub unicode_placeholder: bool,
    /// `C=1`: the cursor must not move after this placement.
    pub no_cursor_move: bool,
    /// `P`: parent image id for a relative placement.
    pub parent_image: Option<u32>,
    /// `Q`: parent placement id for a relative placement.
    pub parent_placement: Option<u32>,
    /// `H`: horizontal cell offset from the parent placement.
    pub h_offset: i32,
    /// `V`: vertical cell offset from the parent placement.
    pub v_offset: i32,
    /// `w`: display/source rectangle width in pixels, 0 when unspecified.
    pub source_width: u32,
    /// `h`: display/source rectangle height in pixels, 0 when unspecified.
    pub source_height: u32,
    /// `N` usage hint bitmask: transient (bit 0) when true.
    pub transient: bool,
}
