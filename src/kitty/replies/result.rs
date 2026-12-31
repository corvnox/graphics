// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty protocol failure and command result values.

use super::super::types::KittyAction;

/// A static protocol error code and message.
#[derive(Clone, Copy)]
pub(crate) struct Failure {
    pub(crate) code: &'static str,
    pub(crate) message: &'static str,
}

impl Failure {
    pub(crate) const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }
}

/// The result of processing one complete command.
pub(crate) struct CommandResult {
    pub(crate) action: Option<KittyAction>,
    pub(crate) reply: Option<Result<u32, (u32, Failure)>>,
    pub(crate) changed: bool,
}

impl CommandResult {
    /// Builds an error result with no action and no state change.
    pub(crate) fn error(id: u32, failure: Failure) -> Self {
        Self {
            action: None,
            reply: Some(Err((id, failure))),
            changed: false,
        }
    }
}
