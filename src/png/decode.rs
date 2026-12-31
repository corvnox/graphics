// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG decoding entry point.

use super::bytes::error;
use super::chunks::parse_chunks;
use super::convert::convert_to_rgba;
use super::unfilter::unfilter;
use crate::error::GraphicsError;
use crate::types::{Limits, RgbaImage};
use crate::zlib::inflate_zlib;

const SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// Decodes a PNG image into an RGBA8 image.
///
/// The decoder verifies the PNG signature and every chunk CRC-32, requires
/// `IHDR` first and `IEND` last, ignores unknown ancillary chunks, rejects
/// unknown critical chunks, enforces chunk ordering for `PLTE`, `tRNS` and
/// `IDAT`, and rejects non-zero interlace methods. Multiple consecutive `IDAT`
/// chunks are concatenated and inflated with [`inflate_zlib`] bounded to the
/// exact expected scanline byte count.
///
/// # Errors
///
/// Returns [`GraphicsError`] when the signature, chunk structure, CRC,
/// header, palette, transparency, compressed image data, filter bytes or
/// decompressed byte count are invalid or unsupported, or when the input
/// exceeds the provided [`Limits`].
pub fn decode_png(input: &[u8], limits: &Limits) -> Result<RgbaImage, GraphicsError> {
    if input.len() > limits.max_payload_bytes {
        return Err(error("PNG payload exceeds maximum payload bytes"));
    }
    if input.len() < SIGNATURE.len() {
        return Err(error("PNG signature is truncated"));
    }
    if input[..SIGNATURE.len()] != SIGNATURE {
        return Err(error("invalid PNG signature"));
    }

    let state = parse_chunks(input, limits)?;
    let header = state
        .header
        .ok_or_else(|| error("PNG is missing IHDR chunk"))?;

    let raw = inflate_zlib(&state.idat, header.raw_len)?;
    if raw.len() != header.raw_len {
        return Err(error("PNG decompressed image data has unexpected length"));
    }
    let raw = unfilter(raw, &header)?;
    let pixels = convert_to_rgba(
        &raw,
        &header,
        state.palette.as_deref(),
        state.trns_gray,
        state.trns_rgb,
    )?;
    RgbaImage::new(header.width, header.height, pixels)
}
