// SPDX-License-Identifier: GPL-3.0-or-later

//! Static zlib error construction.

use crate::error::GraphicsError;

/// Builds a [`GraphicsError`] with a static message.
pub(super) fn error(message: &'static str) -> GraphicsError {
    GraphicsError::new(message)
}
