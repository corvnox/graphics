// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation frame, control and compose value types.

use crate::types::RgbaImage;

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
