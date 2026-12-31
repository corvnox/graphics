// SPDX-License-Identifier: GPL-3.0-or-later

//! Single-shot `File=` command handling.

use super::args::parse_args;
use super::decode::decode_image;
use super::decoder::Iterm2Decoder;
use super::format::{check_payload_len, display, split_args_data};
use super::types::{FileParams, Iterm2Action};
use crate::error::GraphicsError;
use crate::types::Limits;

impl Iterm2Decoder {
    pub(super) fn handle_single(
        &mut self,
        rest: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> Result<Iterm2Action, GraphicsError> {
        let (args, data) = split_args_data(rest, "File")?;
        let mut params = FileParams::default();
        parse_args(args, &mut params, limits)?;
        check_payload_len(data.len(), limits)?;
        if !params.inline {
            return Ok(Iterm2Action::Ignore);
        }
        let image = decode_image(data, &params, limits)?;
        Ok(display(image, &params, cell_width, cell_height))
    }
}
