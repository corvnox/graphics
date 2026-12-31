// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 decoder action and argument types.

use alloc::vec::Vec;

use crate::types::RgbaImage;

/// PNG file signature checked before handing bytes to the PNG decoder.
pub(super) const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// Result of processing one iTerm2 inline image command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Iterm2Action {
    /// Display the decoded image, optionally constrained to terminal cells.
    Display {
        /// Decoded RGBA image.
        image: RgbaImage,
        /// Requested width in terminal cells, when a cell or pixel width was given.
        cols: Option<u32>,
        /// Requested height in terminal cells, when a cell or pixel height was given.
        rows: Option<u32>,
    },
    /// The command was understood but produces no visible placement.
    Ignore,
}

/// Width or height request parsed from the iTerm2 file arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dimension {
    /// `auto`: preserve the natural size.
    Auto,
    /// `N`: a number of terminal cells.
    Cells(u32),
    /// `Npx`: a pixel size.
    Pixels(u32),
    /// `N%`: a percentage (best effort: treated as auto).
    Percent(u32),
    /// No dimension was supplied.
    Unspecified,
}

impl Dimension {
    pub(super) fn resolve(self, cell_size: u32) -> Option<u32> {
        match self {
            Self::Cells(cells) if cells > 0 => Some(cells),
            Self::Pixels(pixels) if pixels > 0 && cell_size > 0 => Some(pixels.div_ceil(cell_size)),
            Self::Auto
            | Self::Cells(_)
            | Self::Pixels(_)
            | Self::Percent(_)
            | Self::Unspecified => None,
        }
    }
}

/// Parsed file metadata shared by single-part and chunked commands.
#[derive(Clone, Debug)]
pub(super) struct FileParams {
    pub(super) width: Dimension,
    pub(super) height: Dimension,
    pub(super) inline: bool,
    pub(super) name_non_png: bool,
}

impl Default for FileParams {
    fn default() -> Self {
        Self {
            width: Dimension::Unspecified,
            height: Dimension::Unspecified,
            inline: true,
            name_non_png: false,
        }
    }
}

/// Accumulated state for a chunked `FilePart=` transfer.
#[derive(Debug)]
pub(super) struct PendingFile {
    pub(super) data: Vec<u8>,
    pub(super) params: FileParams,
}
