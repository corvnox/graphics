// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG IHDR and chunk stream helpers.

use super::checksum::SIGNATURE;
pub(super) use super::checksum::chunk;

pub(super) fn ihdr_data_with(
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    compression: u8,
    filter_method: u8,
    interlace: u8,
) -> Vec<u8> {
    let mut data = Vec::with_capacity(13);
    data.extend_from_slice(&width.to_be_bytes());
    data.extend_from_slice(&height.to_be_bytes());
    data.push(bit_depth);
    data.push(color_type);
    data.push(compression);
    data.push(filter_method);
    data.push(interlace);
    data
}

pub(super) fn ihdr_data(width: u32, height: u32, bit_depth: u8, color_type: u8) -> Vec<u8> {
    ihdr_data_with(width, height, bit_depth, color_type, 0, 0, 0)
}
pub(super) fn png_from_chunks(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    for chunk in chunks {
        out.extend_from_slice(chunk);
    }
    out
}
