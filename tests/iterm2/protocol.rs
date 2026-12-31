// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 decoder test call and assertion helpers.

use corvnox_graphics::{GraphicsError, Iterm2Action, Iterm2Decoder, Limits, RgbaImage};

pub(super) const CELL_WIDTH: u32 = 8;
pub(super) const CELL_HEIGHT: u32 = 16;
pub(super) fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for group in data.chunks(3) {
        let first = group[0];
        let second = group.get(1).copied().unwrap_or(0);
        let third = group.get(2).copied().unwrap_or(0);
        out.push(ALPHABET[(first >> 2) as usize] as char);
        out.push(ALPHABET[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        if group.len() > 1 {
            out.push(ALPHABET[(((second & 0x0F) << 2) | (third >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if group.len() > 2 {
            out.push(ALPHABET[(third & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub(super) fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    assert!(x < image.width && y < image.height, "pixel out of bounds");
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

pub(super) fn assert_sample_image(image: &RgbaImage) {
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(pixel(image, 0, 0), [255, 0, 0, 255]);
    assert_eq!(pixel(image, 1, 0), [0, 255, 0, 255]);
    assert_eq!(pixel(image, 0, 1), [0, 0, 255, 255]);
    assert_eq!(pixel(image, 1, 1), [255, 255, 255, 255]);
}

pub(super) fn display_action(
    result: Option<Iterm2Action>,
) -> (RgbaImage, Option<u32>, Option<u32>) {
    match result {
        Some(Iterm2Action::Display { image, cols, rows }) => (image, cols, rows),
        other => panic!("expected Display, got {other:?}"),
    }
}

pub(super) fn call(
    decoder: &mut Iterm2Decoder,
    payload: &str,
    limits: &Limits,
) -> Result<Option<Iterm2Action>, GraphicsError> {
    decoder.handle(payload.as_bytes(), limits, CELL_WIDTH, CELL_HEIGHT)
}
