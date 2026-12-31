// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty decoder test call and reply helpers.

use corvnox_graphics::{KittyDecoder, KittyOutcome, Limits, RgbaImage};

pub(super) const ESC_G: &[u8] = b"\x1b_G";
pub(super) const ST: &[u8] = b"\x1b\\";
pub(super) fn control_payload(control: &str, data: &[u8]) -> Vec<u8> {
    let mut payload = control.as_bytes().to_vec();
    payload.push(b';');
    payload.extend_from_slice(data);
    payload
}

pub(super) fn handle(decoder: &mut KittyDecoder, payload: &[u8], limits: &Limits) -> KittyOutcome {
    decoder.handle(payload, limits, 10, 10)
}

pub(super) fn expect_ok_reply(id: u32) -> Vec<u8> {
    let mut reply = ESC_G.to_vec();
    reply.extend_from_slice(format!("i={id};OK").as_bytes());
    reply.extend_from_slice(ST);
    reply
}

pub(super) fn assert_error_reply(reply: &[u8], id: u32) {
    assert!(
        reply.starts_with(ESC_G),
        "reply must start with APC G: {:?}",
        String::from_utf8_lossy(reply)
    );
    assert!(
        reply.ends_with(ST),
        "reply must end with ST: {:?}",
        String::from_utf8_lossy(reply)
    );
    let text = String::from_utf8_lossy(reply);
    let prefix = format!("i={id};E");
    assert!(
        text.contains(&prefix),
        "expected error for id {id}, got {text:?}"
    );
    let code_part = &text[text.find(";E").expect("error marker") + 2..];
    assert!(
        code_part.contains(':'),
        "error reply must be E<code>:<msg>: {text:?}"
    );
}

pub(super) fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * image.width + x) * 4) as usize;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("four channel pixel")
}
