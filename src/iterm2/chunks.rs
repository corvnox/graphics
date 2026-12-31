// SPDX-License-Identifier: GPL-3.0-or-later

//! Chunked `FilePart=` accumulation.

use alloc::vec::Vec;

use super::args::parse_args;
use super::decoder::Iterm2Decoder;
use super::format::{check_payload_len, split_part};
use super::types::{FileParams, PendingFile};
use crate::error::GraphicsError;
use crate::types::Limits;

impl Iterm2Decoder {
    pub(super) fn handle_part(
        &mut self,
        rest: &[u8],
        limits: &Limits,
    ) -> Result<(), GraphicsError> {
        let (args, data) = split_part(rest);
        let result = self.append_part(args, data, limits);
        if result.is_err() {
            self.reset();
        }
        result
    }

    pub(super) fn append_part(
        &mut self,
        args: &[u8],
        data: &[u8],
        limits: &Limits,
    ) -> Result<(), GraphicsError> {
        check_payload_len(data.len(), limits)?;

        if let Some(pending) = self.pending.as_mut() {
            parse_args(args, &mut pending.params, limits)?;
            let total = pending.data.len().checked_add(data.len()).ok_or_else(|| {
                GraphicsError::new("iTerm2 payload exceeds maximum payload bytes")
            })?;
            if total > limits.max_payload_bytes {
                return Err(GraphicsError::new(
                    "iTerm2 payload exceeds maximum payload bytes",
                ));
            }
            pending.data.extend_from_slice(data);
        } else {
            let mut params = FileParams::default();
            parse_args(args, &mut params, limits)?;
            let mut buffer = Vec::new();
            if buffer.try_reserve(data.len()).is_err() {
                return Err(GraphicsError::new("iTerm2 payload allocation failed"));
            }
            buffer.extend_from_slice(data);
            self.pending = Some(PendingFile {
                data: buffer,
                params,
            });
        }

        Ok(())
    }
}
