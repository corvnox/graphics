// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty `a=a` animation playback control decoding.

use super::super::control::Control;
use super::super::replies::{CommandResult, Failure};
use super::super::types::{KittyAction, KittyAnimationControl};

/// Processes `a=a` (control animation).
pub(crate) fn control_animation(control: &Control) -> CommandResult {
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
