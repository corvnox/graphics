// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty reply framing helpers.

use alloc::format;
use alloc::vec::Vec;

use super::super::types::KittyOutcome;
use super::result::Failure;

/// Builds an outcome containing only an error reply unless quiet mode
/// suppresses it.
pub(crate) fn error_outcome(id: u32, failure: Failure, quiet: u8) -> KittyOutcome {
    let mut outcome = KittyOutcome::default();
    if quiet < 2 {
        outcome.replies.push(error_reply(id, failure));
    }
    outcome
}

/// Builds a framed `OK` protocol reply.
pub(super) fn ok_reply(id: u32) -> Vec<u8> {
    format!("\x1b_Gi={id};OK\x1b\\").into_bytes()
}

/// Builds a framed error protocol reply.
pub(super) fn error_reply(id: u32, failure: Failure) -> Vec<u8> {
    format!("\x1b_Gi={id};E{}:{}\x1b\\", failure.code, failure.message).into_bytes()
}
