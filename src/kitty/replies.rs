// SPDX-License-Identifier: GPL-3.0-or-later

//! Protocol failure values, framed replies and command dispatch.

use alloc::format;
use alloc::vec::Vec;

use super::animation::{compose, control_animation, frame};
use super::control::Control;
use super::delete::delete;
use super::place::{place, placement_options};
use super::query::query;
use super::transmit::transmit;
use super::types::{KittyAction, KittyOutcome};
use crate::types::Limits;

/// A static protocol error code and message.
#[derive(Clone, Copy)]
pub(super) struct Failure {
    pub(super) code: &'static str,
    pub(super) message: &'static str,
}

impl Failure {
    pub(super) const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }
}

/// The result of processing one complete command.
pub(super) struct CommandResult {
    pub(super) action: Option<KittyAction>,
    pub(super) reply: Option<Result<u32, (u32, Failure)>>,
    pub(super) changed: bool,
}

impl CommandResult {
    /// Builds an error result with no action and no state change.
    pub(super) fn error(id: u32, failure: Failure) -> Self {
        Self {
            action: None,
            reply: Some(Err((id, failure))),
            changed: false,
        }
    }
}

/// Builds an outcome containing only an error reply unless quiet mode
/// suppresses it.
pub(super) fn error_outcome(id: u32, failure: Failure, quiet: u8) -> KittyOutcome {
    let mut outcome = KittyOutcome::default();
    if quiet < 2 {
        outcome.replies.push(error_reply(id, failure));
    }
    outcome
}

/// Builds a framed `OK` protocol reply.
fn ok_reply(id: u32) -> Vec<u8> {
    format!("\x1b_Gi={id};OK\x1b\\").into_bytes()
}

/// Builds a framed error protocol reply.
pub(super) fn error_reply(id: u32, failure: Failure) -> Vec<u8> {
    format!("\x1b_Gi={id};E{}:{}\x1b\\", failure.code, failure.message).into_bytes()
}

/// Dispatches a complete command to its action implementation and applies
/// quiet-mode reply filtering.
pub(super) fn process_command(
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
