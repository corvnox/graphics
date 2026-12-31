// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 payload splitting and display construction.

use super::types::{FileParams, Iterm2Action};
use crate::error::GraphicsError;
use crate::types::{Limits, RgbaImage};

pub(super) fn display(
    image: RgbaImage,
    params: &FileParams,
    cell_width: u32,
    cell_height: u32,
) -> Iterm2Action {
    Iterm2Action::Display {
        image,
        cols: params.width.resolve(cell_width),
        rows: params.height.resolve(cell_height),
    }
}

pub(super) fn check_payload_len(len: usize, limits: &Limits) -> Result<(), GraphicsError> {
    if len > limits.max_payload_bytes {
        return Err(GraphicsError::new(
            "iTerm2 payload exceeds maximum payload bytes",
        ));
    }
    Ok(())
}

/// Splits required `args:data` syntax at the first colon.
pub(super) fn split_args_data<'a>(
    rest: &'a [u8],
    command: &str,
) -> Result<(&'a [u8], &'a [u8]), GraphicsError> {
    match rest.iter().position(|&byte| byte == b':') {
        Some(index) => Ok((&rest[..index], &rest[index + 1..])),
        None => Err(GraphicsError::new(alloc::format!(
            "iTerm2 {command} payload is missing ':' separator"
        ))),
    }
}

/// Splits optional `args:data` syntax; without a colon the whole rest is data.
pub(super) fn split_part(rest: &[u8]) -> (&[u8], &[u8]) {
    match rest.iter().position(|&byte| byte == b':') {
        Some(index) => (&rest[..index], &rest[index + 1..]),
        None => (&[], rest),
    }
}
