// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty placement payload encoding helpers.

pub(super) const ESC_G: &[u8] = b"\x1b_G";
pub(super) fn encode_base64(data: &[u8]) -> Vec<u8> {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = Vec::new();
    for chunk in data.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        output.push(TABLE[usize::from(first >> 2)]);
        output.push(TABLE[usize::from(((first & 0x03) << 4) | (second >> 4))]);
        if chunk.len() > 1 {
            output.push(TABLE[usize::from(((second & 0x0F) << 2) | (third >> 6))]);
        } else {
            output.push(b'=');
        }
        if chunk.len() > 2 {
            output.push(TABLE[usize::from(third & 0x3F)]);
        } else {
            output.push(b'=');
        }
    }
    output
}
pub(super) fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Vec<u8> {
    vec![red, green, blue, alpha]
}
