// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty `a=f` animation frame decoding.

use super::super::control::Control;
use super::super::replies::{CommandResult, Failure};
use super::super::transmit::decode_kitty_image;
use super::super::types::{KittyAction, KittyFrame};
use crate::types::Limits;

/// Processes `a=f` (transmit animation frame data).
pub(crate) fn frame(control: &Control, data: &[u8], limits: &Limits) -> CommandResult {
    let Some(image_id) = control.image_id else {
        return CommandResult::error(0, Failure::new("EINVAL", "image id required"));
    };
    let image = match decode_kitty_image(control, data, limits) {
        Ok(image) => image,
        Err(failure) => return CommandResult::error(image_id, failure),
    };
    let (Ok(x), Ok(y)) = (u32::try_from(control.x), u32::try_from(control.y)) else {
        return CommandResult::error(
            image_id,
            Failure::new("EINVAL", "negative frame rectangle offset"),
        );
    };
    if control.x_pixel != 0 && control.x_pixel != 1 {
        return CommandResult::error(
            image_id,
            Failure::new("EINVAL", "invalid frame composition mode"),
        );
    }
    let gap_ms = (control.z != 0).then_some(control.z);
    CommandResult {
        action: Some(KittyAction::Frame {
            image_id,
            frame: KittyFrame {
                number: control.rows,
                base_frame: control.cols,
                x,
                y,
                overwrite: control.x_pixel == 1,
                background: control.background.unwrap_or(0),
                gap_ms,
                transient: control.transient,
                image,
            },
        }),
        reply: Some(Ok(image_id)),
        changed: true,
    }
}
