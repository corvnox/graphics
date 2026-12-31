// SPDX-License-Identifier: GPL-3.0-or-later

//! Stateful iTerm2 inline image decoder.

use super::types::{Iterm2Action, PendingFile};
use crate::error::GraphicsError;
use crate::types::Limits;

/// Stateful decoder for iTerm2 inline image commands.
///
/// The decoder is fed OSC 1337 payloads after the `1337;` prefix. It handles
/// single-shot `File=` payloads and multi-part `FilePart=`/`FileEnd`
/// transfers, accumulating base64 text in bounded state and decoding PNG
/// images only.
#[derive(Debug, Default)]
pub struct Iterm2Decoder {
    pub(super) pending: Option<PendingFile>,
}

impl Iterm2Decoder {
    /// Creates a decoder with no pending chunked transfer.
    pub const fn new() -> Self {
        Self { pending: None }
    }

    /// Discards any pending chunked transfer.
    pub fn reset(&mut self) {
        self.pending = None;
    }

    /// Processes one iTerm2 OSC 1337 payload after the `1337;` prefix.
    ///
    /// `File=` and `FileEnd` return `Ok(Some(Display))` or `Ok(Some(Ignore))`;
    /// `FilePart=` appends to the pending transfer and returns `Ok(None)`.
    /// Commands other than file transfers are reported as
    /// `Ok(Some(Iterm2Action::Ignore))`.
    ///
    /// # Errors
    ///
    /// Returns [`GraphicsError`] for malformed arguments or base64, when a
    /// transfer exceeds `limits.max_payload_bytes`, when `FileEnd` has no
    /// pending transfer, or when the image is not a valid PNG file.
    pub fn handle(
        &mut self,
        payload: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> Result<Option<Iterm2Action>, GraphicsError> {
        if let Some(rest) = payload.strip_prefix(b"File=") {
            let action = self.handle_single(rest, limits, cell_width, cell_height)?;
            return Ok(Some(action));
        }

        if let Some(rest) = payload.strip_prefix(b"FilePart=") {
            self.handle_part(rest, limits)?;
            return Ok(None);
        }

        if payload == b"FileEnd" {
            let action = self.finish(limits, cell_width, cell_height)?;
            return Ok(Some(action));
        }

        if let Some(rest) = payload.strip_prefix(b"FileEnd=") {
            let action = self.handle_end(rest, limits, cell_width, cell_height)?;
            return Ok(Some(action));
        }

        Ok(Some(Iterm2Action::Ignore))
    }
}
