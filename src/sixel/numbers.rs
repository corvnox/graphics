// SPDX-License-Identifier: GPL-3.0-or-later

//! Sixel numeric parameter parsing helpers.

use crate::error::GraphicsError;

/// Reads an unsigned decimal integer without leading separators.
///
/// Returns `Ok(None)` when the current byte is not an ASCII digit and `Err`
/// when the value does not fit in a `u32`.
pub(super) fn read_number(bytes: &[u8], pos: &mut usize) -> Result<Option<u32>, GraphicsError> {
    let start = *pos;
    let mut value: u32 = 0;

    while let Some(&byte) = bytes.get(*pos) {
        if !byte.is_ascii_digit() {
            break;
        }
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add(u32::from(byte - b'0')))
            .ok_or_else(|| GraphicsError::new("sixel number exceeds 32-bit range"))?;
        *pos += 1;
    }

    if *pos == start {
        Ok(None)
    } else {
        Ok(Some(value))
    }
}

/// Reads a required decimal integer or reports `message`.
pub(super) fn read_required(
    bytes: &[u8],
    pos: &mut usize,
    message: &'static str,
) -> Result<u32, GraphicsError> {
    read_number(bytes, pos)?.ok_or_else(|| GraphicsError::new(message))
}

/// Consumes a `;` separator or fails.
pub(super) fn expect_semicolon(bytes: &[u8], pos: &mut usize) -> Result<(), GraphicsError> {
    if bytes.get(*pos) == Some(&b';') {
        *pos += 1;
        Ok(())
    } else {
        Err(GraphicsError::new(
            "sixel parameter missing semicolon separator",
        ))
    }
}

/// Reads one `0..=100` RGB component and scales it to `0..=255`.
pub(super) fn read_component(bytes: &[u8], pos: &mut usize) -> Result<u8, GraphicsError> {
    let value = read_required(bytes, pos, "sixel color component missing")?;
    if value > 100 {
        return Err(GraphicsError::new(
            "sixel color component must be within 0..=100",
        ));
    }
    Ok(((value * 255 + 50) / 100) as u8)
}
