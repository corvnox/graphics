// SPDX-License-Identifier: GPL-3.0-or-later

//! Store outcome type.

use alloc::vec::Vec;

/// The result of handling one graphics payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphicsOutcome {
    /// Whether any image, placement or reply output changed.
    pub changed: bool,
    /// Protocol replies to send to the client.
    pub replies: Vec<Vec<u8>>,
}
