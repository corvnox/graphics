// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG image header representation and IHDR validation.

use super::bytes::{error, read_u32};
use super::layout::build_header;
use crate::error::GraphicsError;
use crate::types::Limits;

/// Validated PNG image header fields needed by later decoding stages.
pub(super) struct Header {
    /// Image width in pixels.
    pub(super) width: u32,
    /// Image height in pixels.
    pub(super) height: u32,
    /// Image width as an addressable `usize`.
    pub(super) width_px: usize,
    /// Image height as an addressable `usize`.
    pub(super) height_px: usize,
    /// Bits per sample (8 or 16).
    pub(super) bit_depth: u8,
    /// PNG color type.
    pub(super) color_type: u8,
    /// Bytes per pixel, used as the filter stride.
    pub(super) bpp: usize,
    /// Filtered bytes in one scanline, excluding the filter byte.
    pub(super) row_bytes: usize,
    /// Scanline stride including the leading filter byte.
    pub(super) stride: usize,
    /// Expected inflated data length for all filtered scanlines.
    pub(super) raw_len: usize,
    /// Expected RGBA8 output length.
    pub(super) out_len: usize,
}

/// Parses and validates a 13-byte `IHDR` chunk payload against `limits`.
pub(super) fn parse_ihdr(data: &[u8], limits: &Limits) -> Result<Header, GraphicsError> {
    if data.len() != 13 {
        return Err(error("PNG IHDR chunk must be 13 bytes"));
    }

    let width = read_u32(data, 0)?;
    let height = read_u32(data, 4)?;
    let bit_depth = data[8];
    let color_type = data[9];
    let compression = data[10];
    let filter_method = data[11];
    let interlace = data[12];

    if width == 0 || height == 0 {
        return Err(error("PNG dimensions must be non-zero"));
    }
    if width > limits.max_dimension || height > limits.max_dimension {
        return Err(error("PNG dimensions exceed maximum dimension"));
    }
    if compression != 0 {
        return Err(error("unsupported PNG compression method"));
    }
    if filter_method != 0 {
        return Err(error("unsupported PNG filter method"));
    }
    if interlace != 0 {
        return Err(error("PNG interlacing is not supported"));
    }

    let channels = match (color_type, bit_depth) {
        (0, 8 | 16) => 1usize,
        (2, 8 | 16) => 3,
        (3, 8) => 1,
        (3, 16) => return Err(error("16-bit palette PNG is not supported")),
        (4, 8 | 16) => 2,
        (6, 8 | 16) => 4,
        (_, 8 | 16) => return Err(error("unsupported PNG color type")),
        _ => return Err(error("unsupported PNG bit depth")),
    };

    build_header(width, height, bit_depth, color_type, channels, limits)
}
