// SPDX-License-Identifier: GPL-3.0-or-later

//! Chunked transfer finalization (`FileEnd` and `FileEnd=`).

use super::decode::decode_image;
use super::decoder::Iterm2Decoder;
use super::format::{display, split_part};
use super::types::Iterm2Action;
use crate::error::GraphicsError;
use crate::types::Limits;

impl Iterm2Decoder {
    pub(super) fn handle_end(
        &mut self,
        rest: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> Result<Iterm2Action, GraphicsError> {
        let (args, data) = split_part(rest);
        if self.pending.is_none() {
            return Err(GraphicsError::new(
                "iTerm2 FileEnd without a pending FilePart",
            ));
        }

        let append_result = self.append_part(args, data, limits);
        if append_result.is_err() {
            self.reset();
            return Err(append_result
                .err()
                .unwrap_or_else(|| GraphicsError::new("iTerm2 FileEnd failed to append data")));
        }

        self.finish(limits, cell_width, cell_height)
    }

    pub(super) fn finish(
        &mut self,
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> Result<Iterm2Action, GraphicsError> {
        let pending = self
            .pending
            .take()
            .ok_or_else(|| GraphicsError::new("iTerm2 FileEnd without a pending FilePart"))?;

        if pending.data.len() > limits.max_payload_bytes {
            return Err(GraphicsError::new(
                "iTerm2 payload exceeds maximum payload bytes",
            ));
        }
        if !pending.params.inline {
            return Ok(Iterm2Action::Ignore);
        }

        let image = decode_image(&pending.data, &pending.params, limits)?;
        Ok(display(image, &pending.params, cell_width, cell_height))
    }
}
