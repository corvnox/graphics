// SPDX-License-Identifier: GPL-3.0-or-later

//! Public values produced by the bounded kitty graphics decoder.
//!
//! The types mirror the protocol actions and placement geometry without
//! touching an image store, filesystem, shared memory or renderer.

use alloc::vec::Vec;

use crate::types::RgbaImage;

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

/// One decoded animation frame transmitted with `a=f`.
///
/// The frame data is decoded immediately under the configured [`crate::Limits`]
/// and is composed by the store onto the target image canvas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KittyFrame {
    /// `r`: 1-based frame number to edit, or `None` to append a new frame.
    pub number: Option<u32>,
    /// `c`: 1-based frame number used as the base canvas for a new frame.
    pub base_frame: Option<u32>,
    /// `x`: left edge in pixels of the frame update rectangle.
    pub x: u32,
    /// `y`: top edge in pixels of the frame update rectangle.
    pub y: u32,
    /// `X=1`: overwrite pixels instead of alpha blending.
    pub overwrite: bool,
    /// `Y`: background RGBA color (`0xRRGGBBAA`) for unspecified pixels.
    pub background: u32,
    /// `z`: non-zero frame gap in milliseconds; negative is a gapless frame.
    pub gap_ms: Option<i32>,
    /// `N` bit 0: transient usage hint.
    pub transient: bool,
    /// Decoded RGBA rectangle data (`width x height` gives the update size).
    pub image: RgbaImage,
}

/// Animation playback control transmitted with `a=a`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KittyAnimationControl {
    /// `s`: 1 stop, 2 run in loading mode, 3 run and loop when `None` omitted.
    pub state: Option<u8>,
    /// `r`: 1-based frame number affected by a gap update (`z`).
    pub frame: Option<u32>,
    /// `z`: non-zero frame gap in milliseconds; negative is gapless.
    pub gap_ms: Option<i32>,
    /// `c`: 1-based frame number made current (client-driven animations).
    pub current_frame: Option<u32>,
    /// `v`: loop count (1 infinite, larger values loop `v - 1` times).
    pub loops: Option<u32>,
}

/// Rectangular frame composition transmitted with `a=c`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KittyCompose {
    /// `r`: 1-based source frame number.
    pub source_frame: Option<u32>,
    /// `c`: 1-based destination frame number.
    pub dest_frame: Option<u32>,
    /// `x`: left edge in pixels of the destination rectangle.
    pub x: i32,
    /// `y`: top edge in pixels of the destination rectangle.
    pub y: i32,
    /// `w`: rectangle width in pixels; `None`/0 uses the full image width.
    pub width: Option<u32>,
    /// `h`: rectangle height in pixels; `None`/0 uses the full image height.
    pub height: Option<u32>,
    /// `X`: left edge in pixels of the source rectangle.
    pub source_x: i32,
    /// `Y`: top edge in pixels of the source rectangle.
    pub source_y: i32,
    /// `C=1`: overwrite destination pixels instead of alpha blending.
    pub overwrite: bool,
}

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

/// A renderer-facing action produced by a kitty graphics command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KittyAction {
    /// A completed image transmission (`a=t` or `a=T`).
    Transmit {
        /// Image id (`i` key), if non-zero.
        id: Option<u32>,
        /// Decoded RGBA image.
        image: RgbaImage,
        /// Placement for `a=T`, absent for `a=t`.
        placement: Option<KittyPlacement>,
    },
    /// A placement of a previously transmitted image (`a=p`).
    Place {
        /// Image id to place; always non-zero.
        image_id: u32,
        /// Placement geometry and identifiers.
        placement: KittyPlacement,
    },
    /// A delete operation (`a=d`).
    Delete(KittyDelete),
    /// A query command (`a=q`).
    Query {
        /// Query id (`i` key), if non-zero.
        id: Option<u32>,
    },
    /// An animation frame transmission (`a=f`).
    Frame {
        /// Target image id; always non-zero.
        image_id: u32,
        /// Decoded frame rectangle and composition parameters.
        frame: KittyFrame,
    },
    /// Animation playback control (`a=a`).
    ControlAnimation {
        /// Target image id; always non-zero.
        image_id: u32,
        /// Playback, current frame, gap or loop updates.
        control: KittyAnimationControl,
    },
    /// Compose one animation frame rectangle onto another (`a=c`).
    Compose {
        /// Target image id; always non-zero.
        image_id: u32,
        /// Source/destination frame rectangles and mode.
        compose: KittyCompose,
    },
}

/// The bounded result of handling one kitty graphics payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KittyOutcome {
    /// Actions to apply to the image store and renderer, in order.
    pub actions: Vec<KittyAction>,
    /// Protocol replies, already framed as `ESC _ G ... ESC \`.
    pub replies: Vec<Vec<u8>>,
    /// Whether the command changed image or placement state.
    pub changed: bool,
    /// Placement options parsed from the command, if any.
    pub options: KittyPlacementOptions,
}
