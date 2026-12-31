// SPDX-License-Identifier: GPL-3.0-or-later

//! Protocol payload routing type.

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
