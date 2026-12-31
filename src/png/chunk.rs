// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG chunk header parsing and CRC verification.

use super::bytes::{error, read_u32};
use super::crc::crc32;
use crate::error::GraphicsError;

pub(super) struct Chunk<'a> {
    pub(super) kind: [u8; 4],
    pub(super) data: &'a [u8],
    pub(super) next: usize,
}

pub(super) fn read_chunk<'a>(
    input: &'a [u8],
    pos: usize,
    saw_chunk: &mut bool,
) -> Result<Chunk<'a>, GraphicsError> {
    if input.len() - pos < 8 {
        return Err(error("PNG chunk header is truncated"));
    }
    let length_u32 = read_u32(input, pos)?;
    let length = usize::try_from(length_u32)
        .map_err(|_| error("PNG chunk length exceeds addressable size"))?;
    let kind: [u8; 4] = input[pos + 4..pos + 8]
        .try_into()
        .map_err(|_| error("PNG chunk header is truncated"))?;
    if !kind.iter().all(|byte| byte.is_ascii_alphabetic()) {
        return Err(error("PNG chunk type is invalid"));
    }
    if !*saw_chunk && kind != *b"IHDR" {
        return Err(error("PNG must begin with an IHDR chunk"));
    }
    *saw_chunk = true;

    let data_start = pos + 8;
    let data_end = data_start
        .checked_add(length)
        .ok_or_else(|| error("PNG chunk length overflow"))?;
    let crc_end = data_end
        .checked_add(4)
        .ok_or_else(|| error("PNG chunk length overflow"))?;
    if crc_end > input.len() {
        return Err(error("PNG chunk is truncated"));
    }
    let expected_crc = read_u32(input, data_end)?;
    if crc32(&input[pos + 4..data_end]) != expected_crc {
        return Err(error("PNG chunk CRC mismatch"));
    }
    Ok(Chunk {
        kind,
        data: &input[data_start..data_end],
        next: crc_end,
    })
}
