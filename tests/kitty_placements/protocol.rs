// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty placement decoder and store call helpers.

use super::encoding::encode_base64;
use corvnox_graphics::{GraphicsOutcome, GraphicsPayload, GraphicsStore, KittyDecoder, Limits};

pub(super) fn kitty(
    store: &mut GraphicsStore,
    control: &str,
    data: &[u8],
    row: u32,
    col: u32,
) -> GraphicsOutcome {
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
) -> GraphicsOutcome {
    store.handle(GraphicsPayload::Kitty { payload, row, col })
}

pub(super) fn decoder_raw(
    decoder: &mut KittyDecoder,
    payload: &[u8],
) -> corvnox_graphics::KittyOutcome {
    decoder.handle(payload, &Limits::default(), 1, 1)
}

pub(super) fn reply_text(reply: &[u8]) -> String {
    String::from_utf8_lossy(reply).into_owned()
}

pub(super) fn has_reply(outcome: &GraphicsOutcome, needle: &str) -> bool {
    outcome
        .replies
        .iter()
        .any(|reply| reply_text(reply).contains(needle))
}

pub(super) fn has_decoder_reply(outcome: &corvnox_graphics::KittyOutcome, needle: &str) -> bool {
    outcome
        .replies
        .iter()
        .any(|reply| reply_text(reply).contains(needle))
}
pub(super) fn placement_ids(store: &GraphicsStore) -> Vec<u32> {
    store
        .placements()
        .iter()
        .map(|placement| placement.id)
        .collect()
}
