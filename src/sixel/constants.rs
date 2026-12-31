// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel protocol constants and palette entry representation.

/// Maximum number of addressable sixel color registers.
pub(super) const MAX_COLOR_REGISTERS: usize = 1024;

/// Lowest sixel data character (`?`, value 0).
pub(super) const SIXEL_MIN: u8 = 0x3F;

/// Highest sixel data character (`~`, value 63).
pub(super) const SIXEL_MAX: u8 = 0x7E;

/// An opaque sixel palette color.
#[derive(Clone, Copy)]
pub(super) struct Color {
    pub(super) r: u8,
    pub(super) g: u8,
    pub(super) b: u8,
}

impl Color {
    /// Default palette entry, matching the VT340 black color 0.
    pub(super) const BLACK: Self = Self { r: 0, g: 0, b: 0 };
}
