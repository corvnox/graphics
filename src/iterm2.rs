// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded decoder for the iTerm2 inline image protocol (`OSC 1337 ; File=...`).

use alloc::vec::Vec;

use crate::base64::decode_base64;
use crate::error::GraphicsError;
use crate::png::decode_png;
use crate::types::{Limits, RgbaImage};

/// PNG file signature checked before handing bytes to the PNG decoder.
const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// Result of processing one iTerm2 inline image command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Iterm2Action {
    /// Display the decoded image, optionally constrained to terminal cells.
    Display {
        /// Decoded RGBA image.
        image: RgbaImage,
        /// Requested width in terminal cells, when a cell or pixel width was given.
        cols: Option<u32>,
        /// Requested height in terminal cells, when a cell or pixel height was given.
        rows: Option<u32>,
    },
    /// The command was understood but produces no visible placement.
    Ignore,
}

/// Width or height request parsed from the iTerm2 file arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dimension {
    /// `auto`: preserve the natural size.
    Auto,
    /// `N`: a number of terminal cells.
    Cells(u32),
    /// `Npx`: a pixel size.
    Pixels(u32),
    /// `N%`: a percentage (best effort: treated as auto).
    Percent(u32),
    /// No dimension was supplied.
    Unspecified,
}

impl Dimension {
    fn resolve(self, cell_size: u32) -> Option<u32> {
        match self {
            Self::Cells(cells) if cells > 0 => Some(cells),
            Self::Pixels(pixels) if pixels > 0 && cell_size > 0 => Some(pixels.div_ceil(cell_size)),
            Self::Auto
            | Self::Cells(_)
            | Self::Pixels(_)
            | Self::Percent(_)
            | Self::Unspecified => None,
        }
    }
}

/// Parsed file metadata shared by single-part and chunked commands.
#[derive(Clone, Debug)]
struct FileParams {
    width: Dimension,
    height: Dimension,
    inline: bool,
    name_non_png: bool,
}

impl Default for FileParams {
    fn default() -> Self {
        Self {
            width: Dimension::Unspecified,
            height: Dimension::Unspecified,
            inline: true,
            name_non_png: false,
        }
    }
}

/// Accumulated state for a chunked `FilePart=` transfer.
#[derive(Debug)]
struct PendingFile {
    data: Vec<u8>,
    params: FileParams,
}

/// Stateful decoder for iTerm2 inline image commands.
///
/// The decoder is fed OSC 1337 payloads after the `1337;` prefix. It handles
/// single-shot `File=` payloads and multi-part `FilePart=`/`FileEnd`
/// transfers, accumulating base64 text in bounded state and decoding PNG
/// images only.
#[derive(Debug, Default)]
pub struct Iterm2Decoder {
    pending: Option<PendingFile>,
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

    fn handle_single(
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

    fn handle_part(&mut self, rest: &[u8], limits: &Limits) -> Result<(), GraphicsError> {
        let (args, data) = split_part(rest);
        let result = self.append_part(args, data, limits);
        if result.is_err() {
            self.reset();
        }
        result
    }

    fn append_part(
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

    fn handle_end(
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

    fn finish(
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

fn display(
    image: RgbaImage,
    params: &FileParams,
    cell_width: u32,
    cell_height: u32,
) -> Iterm2Action {
    Iterm2Action::Display {
        image,
        cols: params.width.resolve(cell_width),
        rows: params.height.resolve(cell_height),
    }
}

fn check_payload_len(len: usize, limits: &Limits) -> Result<(), GraphicsError> {
    if len > limits.max_payload_bytes {
        return Err(GraphicsError::new(
            "iTerm2 payload exceeds maximum payload bytes",
        ));
    }
    Ok(())
}

/// Splits required `args:data` syntax at the first colon.
fn split_args_data<'a>(
    rest: &'a [u8],
    command: &str,
) -> Result<(&'a [u8], &'a [u8]), GraphicsError> {
    match rest.iter().position(|&byte| byte == b':') {
        Some(index) => Ok((&rest[..index], &rest[index + 1..])),
        None => Err(GraphicsError::new(alloc::format!(
            "iTerm2 {command} payload is missing ':' separator"
        ))),
    }
}

/// Splits optional `args:data` syntax; without a colon the whole rest is data.
fn split_part(rest: &[u8]) -> (&[u8], &[u8]) {
    match rest.iter().position(|&byte| byte == b':') {
        Some(index) => (&rest[..index], &rest[index + 1..]),
        None => (&[], rest),
    }
}

fn parse_args(args: &[u8], params: &mut FileParams, limits: &Limits) -> Result<(), GraphicsError> {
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

fn parse_dimension(value: &str) -> Result<Dimension, GraphicsError> {
    if value.eq_ignore_ascii_case("auto") {
        return Ok(Dimension::Auto);
    }
    if value.is_empty() {
        return Err(GraphicsError::new("invalid iTerm2 dimension"));
    }

    let bytes = value.as_bytes();
    if let Some(digits) = value.strip_suffix('%') {
        let number = parse_u32_digits(digits)
            .ok_or_else(|| GraphicsError::new("invalid iTerm2 dimension"))?;
        return Ok(Dimension::Percent(number));
    }
    if bytes.len() >= 2 && bytes[bytes.len() - 2..].eq_ignore_ascii_case(b"px") {
        let number = parse_u32_digits(&value[..value.len() - 2])
            .ok_or_else(|| GraphicsError::new("invalid iTerm2 dimension"))?;
        return Ok(Dimension::Pixels(number));
    }

    let number =
        parse_u32_digits(value).ok_or_else(|| GraphicsError::new("invalid iTerm2 dimension"))?;
    Ok(Dimension::Cells(number))
}

fn parse_u32_digits(value: &str) -> Option<u32> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse::<u32>().ok()
}

fn parse_u64_digits(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok()
}

fn decode_image(
    data: &[u8],
    params: &FileParams,
    limits: &Limits,
) -> Result<RgbaImage, GraphicsError> {
    if params.name_non_png {
        return Err(unsupported_format());
    }
    check_payload_len(data.len(), limits)?;
    let bytes = decode_base64(data, limits.max_payload_bytes)?;
    if bytes.len() > limits.max_payload_bytes {
        return Err(GraphicsError::new(
            "iTerm2 payload exceeds maximum payload bytes",
        ));
    }
    if !bytes.starts_with(&PNG_SIGNATURE) {
        return Err(unsupported_format());
    }
    decode_png(&bytes, limits)
}

fn unsupported_format() -> GraphicsError {
    GraphicsError::new("unsupported iTerm2 image format: only PNG is supported")
}
