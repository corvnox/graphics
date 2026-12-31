// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 dimension and integer argument parsing.

use super::types::Dimension;
use crate::error::GraphicsError;

pub(super) fn parse_dimension(value: &str) -> Result<Dimension, GraphicsError> {
    if value.eq_ignore_ascii_case("auto") {
        return Ok(Dimension::Auto);
    }
    if value.is_empty() {
        return Err(GraphicsError::new("invalid iTerm2 dimension"));
    }

    let bytes = value.as_bytes();
    if let Some(digits) = value.strip_suffix('%') {
        let number = parse_u32_digits(digits)
            .ok_or_else(|| GraphicsError::new("invalid iTerm2 dimension"))?;
        return Ok(Dimension::Percent(number));
    }
    if bytes.len() >= 2 && bytes[bytes.len() - 2..].eq_ignore_ascii_case(b"px") {
        let number = parse_u32_digits(&value[..value.len() - 2])
            .ok_or_else(|| GraphicsError::new("invalid iTerm2 dimension"))?;
        return Ok(Dimension::Pixels(number));
    }

    let number =
        parse_u32_digits(value).ok_or_else(|| GraphicsError::new("invalid iTerm2 dimension"))?;
    Ok(Dimension::Cells(number))
}

pub(super) fn parse_u32_digits(value: &str) -> Option<u32> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse::<u32>().ok()
}

pub(super) fn parse_u64_digits(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok()
}
