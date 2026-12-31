// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG byte-level helpers and error construction.

use crate::error::GraphicsError;

/// Builds a [`GraphicsError`] with a static message.
pub(super) fn error(message: &'static str) -> GraphicsError {
    GraphicsError::new(message)
}

/// Reads a big-endian `u16` at `offset`, returning an error when out of bounds.
pub(super) fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, GraphicsError> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| error("PNG offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| error("PNG data is truncated"))?;
    let array: [u8; 2] = slice
        .try_into()
        .map_err(|_| error("PNG data is truncated"))?;
    Ok(u16::from_be_bytes(array))
}

/// Reads a big-endian `u32` at `offset`, returning an error when out of bounds.
pub(super) fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, GraphicsError> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| error("PNG offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| error("PNG data is truncated"))?;
    let array: [u8; 4] = slice
        .try_into()
        .map_err(|_| error("PNG data is truncated"))?;
    Ok(u32::from_be_bytes(array))
}
