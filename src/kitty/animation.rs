// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty animation command decoding: `a=f` frames, `a=a` control, `a=c` compose.

use super::control::Control;
use super::replies::{CommandResult, Failure};
use super::transmit::decode_kitty_image;
use super::types::{KittyAction, KittyAnimationControl, KittyCompose, KittyFrame};
use crate::types::Limits;

/// Processes `a=f` (transmit animation frame data).
pub(super) fn frame(control: &Control, data: &[u8], limits: &Limits) -> CommandResult {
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

/// Processes `a=a` (control animation).
pub(super) fn control_animation(control: &Control) -> CommandResult {
    let Some(image_id) = control.image_id else {
        return CommandResult::error(0, Failure::new("EINVAL", "image id required"));
    };
    let state = match control.width {
        0 => None,
        1..=3 => Some(control.width as u8),
        _ => {
            return CommandResult::error(
                image_id,
                Failure::new("EINVAL", "invalid animation state"),
            );
        }
    };
    let gap_ms = (control.z != 0).then_some(control.z);
    if gap_ms.is_some() && control.rows.is_none() {
        return CommandResult::error(
            image_id,
            Failure::new("EINVAL", "animation frame required for gap"),
        );
    }
    let animation = KittyAnimationControl {
        state,
        frame: control.rows,
        gap_ms,
        current_frame: control.cols,
        loops: (control.height != 0).then_some(control.height),
    };
    let changed = animation.state.is_some()
        || animation.frame.is_some()
        || animation.gap_ms.is_some()
        || animation.current_frame.is_some()
        || animation.loops.is_some();
    CommandResult {
        action: Some(KittyAction::ControlAnimation {
            image_id,
            control: animation,
        }),
        reply: Some(Ok(image_id)),
        changed,
    }
}

/// Processes `a=c` (compose animation frames).
pub(super) fn compose(control: &Control) -> CommandResult {
    let Some(image_id) = control.image_id else {
        return CommandResult::error(0, Failure::new("EINVAL", "image id required"));
    };
    if control.x < 0
        || control.y < 0
        || control.x_pixel < 0
        || control.y_pixel < 0
        || control
            .background
            .is_some_and(|color| color > i32::MAX as u32)
    {
        return CommandResult::error(
            image_id,
            Failure::new("EINVAL", "negative compose rectangle offset"),
        );
    }
    CommandResult {
        action: Some(KittyAction::Compose {
            image_id,
            compose: KittyCompose {
                source_frame: control.rows,
                dest_frame: control.cols,
                x: control.x,
                y: control.y,
                width: (control.source_width != 0).then_some(control.source_width),
                height: (control.source_height != 0).then_some(control.source_height),
                source_x: control.x_pixel,
                source_y: control.y_pixel,
                overwrite: control.cursor_policy == Some(1),
            },
        }),
        reply: Some(Ok(image_id)),
        changed: true,
    }
}
