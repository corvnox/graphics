// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded, strict Base64 decoding for graphics protocol payloads.

use alloc::vec::Vec;

use crate::error::GraphicsError;

/// Sentinel stored in a decode quartet to mark a padding byte.
const PAD: u8 = 0xFF;

/// Converts one ASCII Base64 alphabet byte to its six-bit value.
fn sextet(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// Decodes strict standard Base64 (`A-Z`, `a-z`, `0-9`, `+`, `/`).
///
/// ASCII whitespace is ignored anywhere in the input. Non-whitespace input is
/// validated before any output allocation:
///
/// - only alphabet characters and trailing `=` padding are accepted;
/// - the significant length must be a multiple of four;
/// - padding is limited to one or two `=` bytes at the very end;
/// - unused bits in a padded final quartet must be zero;
/// - the decoded length must not exceed `max_output` bytes.
///
/// # Errors
///
/// Returns [`GraphicsError`] when the input contains an invalid character,
/// malformed padding, or would decode to more than `max_output` bytes.
pub fn decode_base64(input: &[u8], max_output: usize) -> Result<Vec<u8>, GraphicsError> {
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
        return Ok(Vec::new());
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

#[cfg(test)]
mod tests {
    use super::decode_base64;

    #[test]
    fn decodes_rfc_examples() {
        assert_eq!(decode_base64(b"", 16).expect("empty"), b"");
        assert_eq!(decode_base64(b"Zg==", 16).expect("f"), b"f");
        assert_eq!(decode_base64(b"Zm8=", 16).expect("fo"), b"fo");
        assert_eq!(decode_base64(b"Zm9v", 16).expect("foo"), b"foo");
        assert_eq!(decode_base64(b"Zm9vYmFy", 16).expect("foobar"), b"foobar");
    }

    #[test]
    fn ignores_ascii_whitespace() {
        assert_eq!(
            decode_base64(b" Zm9v\r\nYmFy\t", 16).expect("whitespace"),
            b"foobar"
        );
        assert_eq!(decode_base64(b" \n\t\r\x0c", 0).expect("blank"), b"");
    }

    #[test]
    fn rejects_invalid_alphabet() {
        assert!(decode_base64(b"Zm9*", 16).is_err());
        assert!(decode_base64(b"Zm9_", 16).is_err());
        assert!(decode_base64(b"Zm9-", 16).is_err());
        assert!(decode_base64(&[0x80, 0x81, 0x82, 0x83], 16).is_err());
    }

    #[test]
    fn rejects_malformed_padding() {
        assert!(decode_base64(b"Zg", 16).is_err());
        assert!(decode_base64(b"Zg=", 16).is_err());
        assert!(decode_base64(b"Zg===", 16).is_err());
        assert!(decode_base64(b"====", 16).is_err());
        assert!(decode_base64(b"Z===", 16).is_err());
        assert!(decode_base64(b"Zm=v", 16).is_err());
        assert!(decode_base64(b"Zg==Zg==", 16).is_err());
    }

    #[test]
    fn rejects_nonzero_trailing_bits() {
        assert!(decode_base64(b"Zh==", 16).is_err());
        assert!(decode_base64(b"Zm9=", 16).is_err());
    }

    #[test]
    fn enforces_output_limit_before_decoding() {
        assert!(decode_base64(b"Zm9v", 2).is_err());
        assert_eq!(decode_base64(b"Zm9v", 3).expect("exact cap"), b"foo");
        assert!(decode_base64(b"Zg==", 0).is_err());
    }
}
