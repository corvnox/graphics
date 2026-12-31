// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 file argument parsing.

use super::numbers::{parse_dimension, parse_u64_digits};
use super::types::FileParams;
use crate::error::GraphicsError;
use crate::types::Limits;

pub(super) fn parse_args(
    args: &[u8],
    params: &mut FileParams,
    limits: &Limits,
) -> Result<(), GraphicsError> {
    if args.is_empty() {
        return Ok(());
    }

    let text = core::str::from_utf8(args)
        .map_err(|_| GraphicsError::new("iTerm2 file arguments are not valid UTF-8"))?;

    for pair in text.split(';') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = pair
            .split_once('=')
            .ok_or_else(|| GraphicsError::new("iTerm2 file argument is missing '='"))?;
        let value = value.trim();
        match key {
            "name" => {
                if !value.is_empty() && !is_png_filename(value) {
                    params.name_non_png = true;
                } else if value.is_empty() {
                    params.name_non_png = false;
                }
            }
            "size" => {
                let size = parse_u64_digits(value)
                    .ok_or_else(|| GraphicsError::new("invalid iTerm2 file size"))?;
                if size > limits.max_payload_bytes as u64 {
                    return Err(GraphicsError::new(
                        "iTerm2 payload exceeds maximum payload bytes",
                    ));
                }
            }
            "width" => params.width = parse_dimension(value)?,
            "height" => params.height = parse_dimension(value)?,
            "preserveAspectRatio" => match value {
                "0" | "1" => {}
                _ => {
                    return Err(GraphicsError::new(
                        "invalid iTerm2 preserveAspectRatio value",
                    ));
                }
            },
            "inline" => match value {
                "0" => params.inline = false,
                "1" => params.inline = true,
                _ => return Err(GraphicsError::new("invalid iTerm2 inline value")),
            },
            _ => {}
        }
    }

    Ok(())
}

fn is_png_filename(name: &str) -> bool {
    match name.rsplit_once('.') {
        Some((_, extension)) if !extension.is_empty() => extension.eq_ignore_ascii_case("png"),
        _ => true,
    }
}
