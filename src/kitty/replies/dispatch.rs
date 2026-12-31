// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty command dispatch and reply filtering.

use alloc::vec::Vec;

use super::super::animation::{compose, control_animation, frame};
use super::super::control::Control;
use super::super::delete::delete;
use super::super::place::{place, placement_options};
use super::super::query::query;
use super::super::transmit::transmit;
use super::super::types::KittyOutcome;
use super::framing::{error_reply, ok_reply};
use super::result::{CommandResult, Failure};
use crate::types::Limits;

/// Dispatches a complete command to its action implementation and applies
/// quiet-mode reply filtering.
pub(crate) fn process_command(
    control: &Control,
    data: &[u8],
    limits: &Limits,
    cell_width: u32,
    cell_height: u32,
    action: u8,
    quiet: u8,
) -> KittyOutcome {
    let result = if control.medium.is_some_and(|medium| medium != b'd') {
        CommandResult::error(
            control.image_id.unwrap_or(0),
            Failure::new("EBADF", "unsupported transmission medium"),
        )
    } else {
        match action {
            b't' => transmit(control, data, limits, cell_width, cell_height, false),
            b'T' => transmit(control, data, limits, cell_width, cell_height, true),
            b'p' => place(control),
            b'd' => delete(control),
            b'q' => query(control, data, limits),
            b'f' => frame(control, data, limits),
            b'a' => control_animation(control),
            b'c' => compose(control),
            _ => CommandResult::error(
                control.image_id.unwrap_or(0),
                Failure::new("EINVAL", "unsupported action"),
            ),
        }
    };

    let mut outcome = KittyOutcome {
        actions: Vec::new(),
        replies: Vec::new(),
        changed: result.changed,
        options: placement_options(control),
    };
    if let Some(action) = result.action {
        outcome.actions.push(action);
    }
    match result.reply {
        Some(Ok(id)) if quiet == 0 => outcome.replies.push(ok_reply(id)),
        Some(Err((id, failure))) if quiet < 2 => {
            outcome.replies.push(error_reply(id, failure));
        }
        _ => {}
    }
    outcome
}
