// SPDX-License-Identifier: GPL-3.0-or-later

//! Base64 input validation and output length bound calculation.

use super::alphabet::sextet;
use crate::error::GraphicsError;

/// Validates the input and returns the decoded byte length.
///
/// ASCII whitespace is ignored anywhere in the input. Non-whitespace input is
/// validated before any output allocation:
///
/// - only alphabet characters and trailing `=` padding are accepted;
/// - the significant length must be a multiple of four;
/// - padding is limited to one or two `=` bytes at the very end;
/// - the decoded length must not exceed `max_output` bytes.
pub(super) fn validate_len(input: &[u8], max_output: usize) -> Result<usize, GraphicsError> {
    let mut significant = 0usize;
    let mut padding = 0usize;
    let mut seen_padding = false;

    for &byte in input {
        if byte.is_ascii_whitespace() {
            continue;
        }

        if byte == b'=' {
            seen_padding = true;
            padding = padding
                .checked_add(1)
                .ok_or_else(|| GraphicsError::new("base64 padding overflow"))?;
            if padding > 2 {
                return Err(GraphicsError::new("invalid base64 padding"));
            }
        } else {
            if seen_padding {
                return Err(GraphicsError::new("base64 data after padding"));
            }
            if sextet(byte).is_none() {
                return Err(GraphicsError::new("invalid base64 character"));
            }
        }

        significant = significant
            .checked_add(1)
            .ok_or_else(|| GraphicsError::new("base64 input length overflow"))?;
    }

    if significant == 0 {
        return Ok(0);
    }

    if !significant.is_multiple_of(4) {
        return Err(GraphicsError::new(
            "base64 length is not a multiple of four",
        ));
    }

    let groups = significant / 4;
    let decoded_len = groups
        .checked_mul(3)
        .and_then(|bytes| bytes.checked_sub(padding))
        .ok_or_else(|| GraphicsError::new("base64 length overflow"))?;
    if decoded_len > max_output {
        return Err(GraphicsError::new("base64 output exceeds limit"));
    }

    Ok(decoded_len)
}
