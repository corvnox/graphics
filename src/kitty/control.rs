// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsed kitty graphics control-data block and top-level tokenizer.

use super::keys::parse_control_entry;
use super::replies::Failure;

/// A parsed control-data block.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Control {
    pub(super) action: Option<u8>,
    pub(super) medium: Option<u8>,
    pub(super) format: Option<u32>,
    pub(super) compression: Option<u8>,
    pub(super) has_id: bool,
    pub(super) image_id: Option<u32>,
    pub(super) placement_id: Option<u32>,
    pub(super) more: Option<u8>,
    pub(super) saw_more: bool,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) cols: Option<u32>,
    pub(super) rows: Option<u32>,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) x_pixel: i32,
    pub(super) y_pixel: i32,
    pub(super) has_x: bool,
    pub(super) has_y: bool,
    pub(super) z: i32,
    pub(super) quiet: u8,
    pub(super) has_quiet: bool,
    pub(super) delete: Option<u8>,
    pub(super) background: Option<u32>,
    pub(super) unicode_placeholder: bool,
    pub(super) cursor_policy: Option<u32>,
    pub(super) parent_image: Option<u32>,
    pub(super) parent_placement: Option<u32>,
    pub(super) h_offset: i32,
    pub(super) v_offset: i32,
    pub(super) source_width: u32,
    pub(super) source_height: u32,
    pub(super) transient: bool,
    pub(super) has_command_key: bool,
}

/// Splits payload bytes into control data and the image data after `;`.
pub(super) fn split_payload(payload: &[u8]) -> (&[u8], &[u8]) {
    if let Some(index) = payload.iter().position(|&byte| byte == b';') {
        (&payload[..index], &payload[index + 1..])
    } else {
        (payload, &[])
    }
}

/// Parses `key=value` pairs separated by commas.
pub(super) fn parse_control(bytes: &[u8]) -> Result<Control, (Failure, Option<u32>, u8)> {
    let mut control = Control::default();
    if bytes.is_empty() {
        return Ok(control);
    }

    for token in bytes.split(|&byte| byte == b',') {
        if token.is_empty() {
            continue;
        }
        let Some(equals) = token.iter().position(|&byte| byte == b'=') else {
            return Err((
                Failure::new("EINVAL", "malformed control data"),
                control.image_id,
                control.quiet,
            ));
        };
        let key = &token[..equals];
        let value = &token[equals + 1..];
        if key.len() != 1 {
            continue;
        }
        if let Err(failure) = parse_control_entry(&mut control, key[0], value) {
            return Err((failure, control.image_id, control.quiet));
        }
    }

    Ok(control)
}
