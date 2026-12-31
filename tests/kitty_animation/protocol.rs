// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation decoder and store call helpers.

use super::encoding::encode_base64;
use corvnox_graphics::{GraphicsPayload, GraphicsStore, Limits, RgbaImage};

pub(super) fn kitty(
    store: &mut GraphicsStore,
    control: &str,
    data: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    let mut payload = control.as_bytes().to_vec();
    payload.push(b';');
    payload.extend_from_slice(&encode_base64(data));
    store.handle(GraphicsPayload::Kitty {
        payload: &payload,
        row,
        col,
    })
}

pub(super) fn kitty_raw(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Kitty { payload, row, col })
}

pub(super) fn decoder_raw(
    decoder: &mut corvnox_graphics::KittyDecoder,
    payload: &[u8],
    limits: &Limits,
) -> corvnox_graphics::KittyOutcome {
    decoder.handle(payload, limits, 1, 1)
}

pub(super) fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}

pub(super) fn solid_rgba(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let count = (width * height) as usize;
    let mut pixels = Vec::with_capacity(count * 4);
    for _ in 0..count {
        pixels.extend_from_slice(&color);
    }
    pixels
}

pub(super) fn reply_text(reply: &[u8]) -> String {
    String::from_utf8_lossy(reply).into_owned()
}

pub(super) fn has_reply(outcome: &corvnox_graphics::GraphicsOutcome, needle: &str) -> bool {
    outcome
        .replies
        .iter()
        .any(|reply| reply_text(reply).contains(needle))
}
