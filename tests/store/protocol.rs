// SPDX-License-Identifier: GPL-3.0-or-later

//! Store payload call and reply helpers.

use super::base64::encode_base64;
use corvnox_graphics::{GraphicsPayload, GraphicsStore};

pub(super) const ESC_G: &[u8] = b"\x1b_G";
pub(super) const ST: &[u8] = b"\x1b\\";
pub(super) fn kitty_rgb(control: &str, data: &[u8]) -> Vec<u8> {
    let mut payload = control.as_bytes().to_vec();
    payload.push(b';');
    payload.extend_from_slice(encode_base64(data).as_bytes());
    payload
}

pub(super) fn kitty(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Kitty { payload, row, col })
}

pub(super) fn sixel(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Sixel {
        params: [0, 0, 0],
        payload,
        row,
        col,
    })
}

pub(super) fn iterm2(
    store: &mut GraphicsStore,
    payload: &[u8],
    row: u32,
    col: u32,
) -> corvnox_graphics::GraphicsOutcome {
    store.handle(GraphicsPayload::Iterm2 { payload, row, col })
}

pub(super) fn expect_ok_reply(id: u32) -> Vec<u8> {
    let mut reply = ESC_G.to_vec();
    reply.extend_from_slice(format!("i={id};OK").as_bytes());
    reply.extend_from_slice(ST);
    reply
}

pub(super) const RED_SIXEL: &[u8] = b"\"1;1;2;2#1;2;100;0;0@@";
pub(super) const PIXEL_SIXEL: &[u8] = b"\"1;1;1;1#1;2;100;0;0@";
