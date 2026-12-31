// SPDX-License-Identifier: GPL-3.0-or-later

//! Base64 alphabet mapping and padding sentinel.

/// Sentinel stored in a decode quartet to mark a padding byte.
pub(super) const PAD: u8 = 0xFF;

/// Converts one ASCII Base64 alphabet byte to its six-bit value.
pub(super) fn sextet(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}
