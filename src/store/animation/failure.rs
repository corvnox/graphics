// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation failure carrying a kitty protocol error code.

use crate::error::GraphicsError;

/// An animation failure carrying a kitty protocol error code.
pub(crate) struct AnimationFailure {
    pub(crate) code: &'static str,
    pub(crate) error: GraphicsError,
}

impl AnimationFailure {
    pub(crate) fn new(code: &'static str, message: &'static str) -> Self {
        Self {
            code,
            error: GraphicsError::new(message),
        }
    }
}
