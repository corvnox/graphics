// SPDX-License-Identifier: GPL-3.0-or-later

//! Decimal `u32` and `i32` control-value parsing.

/// Parses a decimal `u32` with no sign or whitespace.
pub(super) fn parse_u32(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut value = 0u32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))?;
    }
    Some(value)
}

/// Parses a decimal `i32` with an optional leading `-`.
pub(super) fn parse_i32(bytes: &[u8]) -> Option<i32> {
    let (negative, digits) = if let Some(rest) = bytes.strip_prefix(b"-") {
        (true, rest)
    } else {
        (false, bytes)
    };
    if digits.is_empty() {
        return None;
    }
    let mut magnitude = 0i64;
    for &byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        magnitude = magnitude
            .checked_mul(10)?
            .checked_add(i64::from(byte - b'0'))?;
        if magnitude > 2_147_483_648 {
            return None;
        }
    }
    if negative {
        Some((-magnitude) as i32)
    } else if magnitude > 2_147_483_647 {
        None
    } else {
        Some(magnitude as i32)
    }
}
