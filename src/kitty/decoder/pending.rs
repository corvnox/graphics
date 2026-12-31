// SPDX-License-Identifier: GPL-3.0-or-later

//! In-progress chunked kitty transmission state.

use alloc::vec::Vec;

use super::super::control::Control;

/// A partially received chunked transmission.
#[derive(Debug)]
pub(super) struct Pending {
    pub(super) control: Control,
    pub(super) data: Vec<u8>,
}
