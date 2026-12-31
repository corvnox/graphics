// SPDX-License-Identifier: GPL-3.0-or-later

//! Strict Base64 decoding entry point.

use alloc::vec::Vec;

use super::alphabet::{PAD, sextet};
use super::validate::validate_len;
use crate::error::GraphicsError;

/// Decodes strict standard Base64 (`A-Z`, `a-z`, `0-9`, `+`, `/`).
///
/// ASCII whitespace is ignored anywhere in the input. Non-whitespace input is
/// validated before any output allocation, including padding form, unused
/// trailing bits in a padded final quartet, and the `max_output` byte cap.
///
/// # Errors
///
/// Returns [`GraphicsError`] when the input contains an invalid character,
/// malformed padding, or would decode to more than `max_output` bytes.
pub fn decode_base64(input: &[u8], max_output: usize) -> Result<Vec<u8>, GraphicsError> {
    let decoded_len = validate_len(input, max_output)?;
    let mut output = Vec::with_capacity(decoded_len);
    let mut quartet = [0u8; 4];
    let mut filled = 0usize;

    for &byte in input {
        if byte.is_ascii_whitespace() {
            continue;
        }

        let value = if byte == b'=' {
            PAD
        } else {
            sextet(byte).ok_or_else(|| GraphicsError::new("invalid base64 character"))?
        };
        quartet[filled] = value;
        filled += 1;
        if filled < 4 {
            continue;
        }

        let [first, second, third, fourth] = quartet;
        filled = 0;

        if first == PAD || second == PAD {
            return Err(GraphicsError::new("invalid base64 padding"));
        }

        match (third, fourth) {
            (PAD, PAD) => {
                if second & 0x0F != 0 {
                    return Err(GraphicsError::new("invalid base64 trailing bits"));
                }
                output.push((first << 2) | (second >> 4));
            }
            (_, PAD) => {
                if third == PAD {
                    return Err(GraphicsError::new("invalid base64 padding"));
                }
                if third & 0x03 != 0 {
                    return Err(GraphicsError::new("invalid base64 trailing bits"));
                }
                output.push((first << 2) | (second >> 4));
                output.push((second << 4) | (third >> 2));
            }
            (PAD, _) => return Err(GraphicsError::new("invalid base64 padding")),
            _ => {
                output.push((first << 2) | (second >> 4));
                output.push((second << 4) | (third >> 2));
                output.push((third << 6) | fourth);
            }
        }
    }

    if filled != 0 || output.len() != decoded_len {
        return Err(GraphicsError::new("invalid base64 length"));
    }

    Ok(output)
}
