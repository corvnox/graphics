// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty reply inspection and store-level error reply replacement.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::error::GraphicsError;

/// Returns true when a kitty reply is an error reply.
pub(super) fn is_error_reply(reply: &[u8]) -> bool {
    reply.windows(2).any(|window| window == b";E")
}

/// Returns true when a kitty reply is an `OK` reply.
pub(super) fn is_ok_reply(reply: &[u8]) -> bool {
    reply.windows(3).any(|window| window == b";OK")
}

/// Builds a [`GraphicsError`] from a kitty error reply.
pub(super) fn kitty_error_from_reply(reply: &[u8]) -> GraphicsError {
    let text = String::from_utf8_lossy(reply);
    GraphicsError::new(format!("kitty graphics command failed: {text}"))
}

/// Replaces the last `OK` reply with an error reply after a store rejection.
pub(super) fn replace_ok_reply(replies: &mut [Vec<u8>], id: u32, code: &str, message: &str) {
    if let Some(reply) = replies.iter_mut().rev().find(|reply| is_ok_reply(reply)) {
        *reply = format!("\x1b_Gi={id};E{code}:{message}\x1b\\").into_bytes();
    }
}
