// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded DEFLATE output append and backreference copy.

use alloc::vec::Vec;

use super::adler::Adler32;
use super::error::error;
use crate::error::GraphicsError;

/// Appends one byte to the output and updates the checksum and limit.
pub(super) fn push_byte(
    output: &mut Vec<u8>,
    adler: &mut Adler32,
    byte: u8,
    max_output: usize,
) -> Result<(), GraphicsError> {
    if output.len() >= max_output {
        return Err(error("zlib output exceeds limit"));
    }
    output.push(byte);
    adler.update(byte);
    Ok(())
}

/// Copies a bounded, overlapping backreference from earlier output.
pub(super) fn copy_backreference(
    output: &mut Vec<u8>,
    adler: &mut Adler32,
    distance: usize,
    length: usize,
    max_output: usize,
) -> Result<(), GraphicsError> {
    if distance == 0 || distance > output.len() {
        return Err(error("backreference distance exceeds produced output"));
    }
    let Some(room) = max_output.checked_sub(output.len()) else {
        return Err(error("zlib output exceeds limit"));
    };
    if length > room {
        return Err(error("zlib output exceeds limit"));
    }
    for _ in 0..length {
        let byte = output[output.len() - distance];
        output.push(byte);
        adler.update(byte);
    }
    Ok(())
}
