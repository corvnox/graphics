// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement failure carrying a kitty protocol error code.

use crate::error::GraphicsError;

/// A placement failure carrying a kitty protocol error code.
pub(crate) struct PlacementFailure {
    pub(crate) code: &'static str,
    pub(crate) error: GraphicsError,
}

impl PlacementFailure {
    pub(super) fn new(code: &'static str, message: &'static str) -> Self {
        Self {
            code,
            error: GraphicsError::new(message),
        }
    }
}
