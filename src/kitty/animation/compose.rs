// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty `a=c` compose action decoding.

use super::super::control::Control;
use super::super::replies::{CommandResult, Failure};
use super::super::types::{KittyAction, KittyCompose};

/// Processes `a=c` (compose animation frames).
pub(crate) fn compose(control: &Control) -> CommandResult {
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
