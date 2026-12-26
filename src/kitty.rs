// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded kitty graphics protocol (APC `G`) command decoding.
//!
//! [`KittyDecoder`] parses graphics command payloads (the bytes following the
//! optional leading `G` introducer byte up to, but excluding, the string
//! terminator), accumulates chunked transmissions (`m=1` through `m=0`) keyed
//! by image id under a strict payload bound, and returns renderer-facing
//! [`KittyAction`] values plus protocol replies. It does not touch the
//! filesystem, shared memory, the renderer or an image store.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec::Vec;

use crate::base64::decode_base64;
use crate::error::GraphicsError;
use crate::png::decode_png;
use crate::types::{Limits, RgbaImage};
use crate::zlib::inflate_zlib;

/// A resolved kitty image placement.
///
/// Cell counts are derived from the transmitted image size and the current
/// cell dimensions when the client omits `c`/`r` and the image is known, or
/// from the aspect ratio when only one of them is given. Placement and image
/// identifiers use `0` as "unspecified" on the wire and are represented as
/// `None` here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KittyPlacement {
    /// Placement id (`p` key), if non-zero.
    pub id: Option<u32>,
    /// Number of columns to display over (`c` key), if known.
    pub cols: Option<u32>,
    /// Number of rows to display over (`r` key), if known.
    pub rows: Option<u32>,
    /// The `x` control value (source rectangle left edge in pixels).
    pub x: i32,
    /// The `y` control value (source rectangle top edge in pixels).
    pub y: i32,
    /// The `X` control value (pixel offset within the first cell).
    pub x_pixel: i32,
    /// The `Y` control value (pixel offset within the first cell).
    pub y_pixel: i32,
    /// The `z` control value (vertical stacking order).
    pub z: i32,
}

/// A delete command selector from an `a=d` action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KittyDelete {
    /// Delete all images, their stored data and all placements (`d=A`).
    All,
    /// Delete all placements without freeing stored image data (`d=a`).
    AllPlacements,
    /// Delete the image with the given id and its placements (`d=i`/`I`).
    Image(u32),
    /// Delete a single placement with the given placement id.
    Placement(u32),
    /// A delete selector that is not supported by this decoder.
    Ignore,
}

/// A renderer-facing action produced by a kitty graphics command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KittyAction {
    /// A completed image transmission (`a=t` or `a=T`).
    Transmit {
        /// Image id (`i` key), if non-zero.
        id: Option<u32>,
        /// Decoded RGBA image.
        image: RgbaImage,
        /// Placement for `a=T`, absent for `a=t`.
        placement: Option<KittyPlacement>,
    },
    /// A placement of a previously transmitted image (`a=p`).
    Place {
        /// Image id to place; always non-zero.
        image_id: u32,
        /// Placement geometry and identifiers.
        placement: KittyPlacement,
    },
    /// A delete operation (`a=d`).
    Delete(KittyDelete),
    /// A query command (`a=q`).
    Query {
        /// Query id (`i` key), if non-zero.
        id: Option<u32>,
    },
}

/// The bounded result of handling one kitty graphics payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KittyOutcome {
    /// Actions to apply to the image store and renderer, in order.
    pub actions: Vec<KittyAction>,
    /// Protocol replies, already framed as `ESC _ G ... ESC \`.
    pub replies: Vec<Vec<u8>>,
    /// Whether the command changed image or placement state.
    pub changed: bool,
}

/// A static protocol error code and message.
#[derive(Clone, Copy)]
struct Failure {
    code: &'static str,
    message: &'static str,
}

impl Failure {
    const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }
}

/// A parsed control-data block.
#[derive(Clone, Copy, Debug, Default)]
struct Control {
    action: Option<u8>,
    medium: Option<u8>,
    format: Option<u32>,
    compression: Option<u8>,
    has_id: bool,
    image_id: Option<u32>,
    placement_id: Option<u32>,
    more: Option<u8>,
    saw_more: bool,
    width: u32,
    height: u32,
    cols: Option<u32>,
    rows: Option<u32>,
    x: i32,
    y: i32,
    x_pixel: i32,
    y_pixel: i32,
    z: i32,
    quiet: u8,
    has_quiet: bool,
    delete: Option<u8>,
    has_command_key: bool,
}

/// A partially received chunked transmission.
#[derive(Debug)]
struct Pending {
    control: Control,
    data: Vec<u8>,
}

/// Stateful decoder for kitty graphics commands.
///
/// The decoder keeps only bounded, in-progress chunk accumulations, keyed by
/// image id (`0` for commands without an id). Chunk data is accumulated as
/// base64 text and bounded by [`Limits::max_payload_bytes`]; the number of
/// simultaneous partial uploads is bounded by [`Limits::max_images`].
#[derive(Debug, Default)]
pub struct KittyDecoder {
    pending: BTreeMap<u32, Pending>,
    active: Option<u32>,
}

impl KittyDecoder {
    /// Creates an empty decoder with no pending chunked transmissions.
    pub const fn new() -> Self {
        Self {
            pending: BTreeMap::new(),
            active: None,
        }
    }

    /// Discards all pending chunked transmissions and active transfer state.
    pub fn reset(&mut self) {
        self.pending.clear();
        self.active = None;
    }

    /// Parses and dispatches one kitty graphics payload.
    ///
    /// The payload is the control-data and base64-image portion of an APC
    /// sequence, with an optional leading `G` byte accepted and stripped.
    /// `cell_width` and `cell_height` are used to resolve omitted placement
    /// column/row counts for transmitted images when they are non-zero.
    ///
    /// Unsupported control keys are ignored. Unsupported actions, media,
    /// formats, malformed control data, invalid image data and limit
    /// violations produce at most one bounded error reply and no actions.
    /// Quiet mode (`q=1`) suppresses `OK` replies; `q=2` suppresses all
    /// replies. A delete command aborts any partially received transmission.
    pub fn handle(
        &mut self,
        payload: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> KittyOutcome {
        let payload = payload.strip_prefix(b"G").unwrap_or(payload);
        let (control_bytes, data) = split_payload(payload);

        let control = match parse_control(control_bytes) {
            Ok(control) => control,
            Err((failure, id, quiet)) => {
                return error_outcome(id.unwrap_or(0), failure, quiet);
            }
        };

        if control.saw_more && !control.has_command_key {
            return self.handle_continuation(control, data, limits, cell_width, cell_height);
        }

        self.handle_new_command(control, data, limits, cell_width, cell_height)
    }

    /// Handles a payload that starts a new command or a chunked transfer.
    fn handle_new_command(
        &mut self,
        control: Control,
        data: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> KittyOutcome {
        let quiet = control.quiet;
        let id = control.image_id.unwrap_or(0);

        if control.saw_more && control.more == Some(1) {
            let key = id;
            let exists = self.pending.contains_key(&key);
            if !exists && self.pending.len() >= limits.max_images {
                return error_outcome(
                    id,
                    Failure::new("ENOSPC", "too many pending transmissions"),
                    quiet,
                );
            }
            if data.len() > limits.max_payload_bytes {
                self.pending.remove(&key);
                if self.active == Some(key) {
                    self.refresh_active();
                }
                return error_outcome(
                    id,
                    Failure::new("ENOSPC", "payload exceeds maximum payload bytes"),
                    quiet,
                );
            }
            let mut buffer = Vec::new();
            if buffer.try_reserve_exact(data.len()).is_err() {
                return error_outcome(id, Failure::new("ENOSPC", "out of memory"), quiet);
            }
            buffer.extend_from_slice(data);
            self.pending.insert(
                key,
                Pending {
                    control,
                    data: buffer,
                },
            );
            self.active = Some(key);
            return KittyOutcome::default();
        }

        let action = control.action.unwrap_or(b't');
        if action == b'd' {
            self.reset();
        }
        process_command(
            &control,
            data,
            limits,
            cell_width,
            cell_height,
            action,
            quiet,
        )
    }

    /// Handles a continuation chunk (`m` present, no command keys).
    fn handle_continuation(
        &mut self,
        control: Control,
        data: &[u8],
        limits: &Limits,
        cell_width: u32,
        cell_height: u32,
    ) -> KittyOutcome {
        let key = if control.has_id {
            control.image_id.unwrap_or(0)
        } else {
            match self.active {
                Some(key) => key,
                None => {
                    return error_outcome(
                        control.image_id.unwrap_or(0),
                        Failure::new("EINVAL", "no chunked transfer in progress"),
                        control.quiet,
                    );
                }
            }
        };
        let id = control.image_id.unwrap_or(key);
        let Some(pending) = self.pending.get_mut(&key) else {
            return error_outcome(
                id,
                Failure::new("EINVAL", "no chunked transfer in progress"),
                control.quiet,
            );
        };

        let total = pending.data.len().checked_add(data.len());
        if !total.is_some_and(|total| total <= limits.max_payload_bytes) {
            self.pending.remove(&key);
            if self.active == Some(key) {
                self.refresh_active();
            }
            return error_outcome(
                id,
                Failure::new("ENOSPC", "payload exceeds maximum payload bytes"),
                control.quiet,
            );
        }
        if pending.data.try_reserve(data.len()).is_err() {
            self.pending.remove(&key);
            if self.active == Some(key) {
                self.refresh_active();
            }
            return error_outcome(id, Failure::new("ENOSPC", "out of memory"), control.quiet);
        }
        pending.data.extend_from_slice(data);

        if control.more == Some(1) {
            return KittyOutcome::default();
        }

        let Some(pending) = self.pending.remove(&key) else {
            return error_outcome(
                id,
                Failure::new("EINVAL", "no chunked transfer in progress"),
                control.quiet,
            );
        };
        if self.active == Some(key) {
            self.refresh_active();
        }

        let mut header = pending.control;
        if header.image_id.is_none() && control.has_id && control.image_id.is_some() {
            header.image_id = control.image_id;
        }
        let quiet = if control.has_quiet {
            control.quiet
        } else {
            header.quiet
        };
        let action = header.action.unwrap_or(b't');
        if action == b'd' {
            self.reset();
        }
        process_command(
            &header,
            &pending.data,
            limits,
            cell_width,
            cell_height,
            action,
            quiet,
        )
    }

    /// Points `active` at the newest remaining pending upload, if any.
    fn refresh_active(&mut self) {
        self.active = self.pending.keys().next_back().copied();
    }
}

/// Splits payload bytes into control data and the image data after `;`.
fn split_payload(payload: &[u8]) -> (&[u8], &[u8]) {
    if let Some(index) = payload.iter().position(|&byte| byte == b';') {
        (&payload[..index], &payload[index + 1..])
    } else {
        (payload, &[])
    }
}

/// Parses a decimal `u32` with no sign or whitespace.
fn parse_u32(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut value = 0u32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))?;
    }
    Some(value)
}

/// Parses a decimal `i32` with an optional leading `-`.
fn parse_i32(bytes: &[u8]) -> Option<i32> {
    let (negative, digits) = if let Some(rest) = bytes.strip_prefix(b"-") {
        (true, rest)
    } else {
        (false, bytes)
    };
    if digits.is_empty() {
        return None;
    }
    let mut magnitude = 0i64;
    for &byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        magnitude = magnitude
            .checked_mul(10)?
            .checked_add(i64::from(byte - b'0'))?;
        if magnitude > 2_147_483_648 {
            return None;
        }
    }
    if negative {
        if magnitude > 2_147_483_648 {
            return None;
        }
        Some((-magnitude) as i32)
    } else {
        if magnitude > 2_147_483_647 {
            return None;
        }
        Some(magnitude as i32)
    }
}

/// Parses `key=value` pairs separated by commas.
fn parse_control(bytes: &[u8]) -> Result<Control, (Failure, Option<u32>, u8)> {
    let mut control = Control::default();
    if bytes.is_empty() {
        return Ok(control);
    }

    for token in bytes.split(|&byte| byte == b',') {
        if token.is_empty() {
            continue;
        }
        let Some(equals) = token.iter().position(|&byte| byte == b'=') else {
            return Err((
                Failure::new("EINVAL", "malformed control data"),
                control.image_id,
                control.quiet,
            ));
        };
        let key = &token[..equals];
        let value = &token[equals + 1..];
        if key.len() != 1 {
            continue;
        }
        let result = parse_control_entry(&mut control, key[0], value);
        if let Err(failure) = result {
            return Err((failure, control.image_id, control.quiet));
        }
    }

    Ok(control)
}

/// Parses and stores one control-data key/value pair.
fn parse_control_entry(control: &mut Control, key: u8, value: &[u8]) -> Result<(), Failure> {
    let invalid = Failure::new("EINVAL", "invalid control value");
    match key {
        b'a' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.action = Some(value[0]);
            control.has_command_key = true;
        }
        b't' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.medium = Some(value[0]);
            control.has_command_key = true;
        }
        b'f' => {
            control.format = Some(parse_u32(value).ok_or(invalid)?);
            control.has_command_key = true;
        }
        b'o' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.compression = Some(value[0]);
            control.has_command_key = true;
        }
        b'i' => {
            let id = parse_u32(value).ok_or(invalid)?;
            control.has_id = true;
            control.image_id = (id != 0).then_some(id);
        }
        b'p' => {
            let id = parse_u32(value).ok_or(invalid)?;
            control.placement_id = (id != 0).then_some(id);
            control.has_command_key = true;
        }
        b'm' => {
            let more = parse_u32(value).ok_or(invalid)?;
            if more > 1 {
                return Err(invalid);
            }
            control.more = Some(more as u8);
            control.saw_more = true;
        }
        b's' => {
            control.width = parse_u32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'v' => {
            control.height = parse_u32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'c' => {
            let cols = parse_u32(value).ok_or(invalid)?;
            control.cols = (cols != 0).then_some(cols);
            control.has_command_key = true;
        }
        b'r' => {
            let rows = parse_u32(value).ok_or(invalid)?;
            control.rows = (rows != 0).then_some(rows);
            control.has_command_key = true;
        }
        b'x' => {
            control.x = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'y' => {
            control.y = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'X' => {
            control.x_pixel = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'Y' => {
            control.y_pixel = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'z' => {
            control.z = parse_i32(value).ok_or(invalid)?;
            control.has_command_key = true;
        }
        b'q' => {
            let quiet = parse_u32(value).ok_or(invalid)?;
            if quiet > 2 {
                return Err(invalid);
            }
            control.quiet = quiet as u8;
            control.has_quiet = true;
        }
        b'd' => {
            if value.len() != 1 {
                return Err(invalid);
            }
            control.delete = Some(value[0]);
            control.has_command_key = true;
        }
        // Feature-query key and unsupported keys are safely ignored.
        _ => {}
    }
    Ok(())
}

/// The result of processing one complete command.
struct CommandResult {
    action: Option<KittyAction>,
    reply: Option<Result<u32, (u32, Failure)>>,
    changed: bool,
}

impl CommandResult {
    /// Builds an error result with no action and no state change.
    fn error(id: u32, failure: Failure) -> Self {
        Self {
            action: None,
            reply: Some(Err((id, failure))),
            changed: false,
        }
    }
}

/// Builds an outcome containing only an error reply unless quiet mode
/// suppresses it.
fn error_outcome(id: u32, failure: Failure, quiet: u8) -> KittyOutcome {
    let mut outcome = KittyOutcome::default();
    if quiet < 2 {
        outcome.replies.push(error_reply(id, failure));
    }
    outcome
}

/// Builds a framed `OK` protocol reply.
fn ok_reply(id: u32) -> Vec<u8> {
    format!("\x1b_Gi={id};OK\x1b\\").into_bytes()
}

/// Builds a framed error protocol reply.
fn error_reply(id: u32, failure: Failure) -> Vec<u8> {
    format!("\x1b_Gi={id};E{}:{}\x1b\\", failure.code, failure.message).into_bytes()
}

/// Dispatches a complete command to its action implementation and applies
/// quiet-mode reply filtering.
fn process_command(
    control: &Control,
    data: &[u8],
    limits: &Limits,
    cell_width: u32,
    cell_height: u32,
    action: u8,
    quiet: u8,
) -> KittyOutcome {
    let result = match action {
        b't' => transmit(control, data, limits, cell_width, cell_height, false),
        b'T' => transmit(control, data, limits, cell_width, cell_height, true),
        b'p' => place(control),
        b'd' => delete(control),
        b'q' => query(control, data, limits),
        _ => CommandResult::error(
            control.image_id.unwrap_or(0),
            Failure::new("EINVAL", "unsupported action"),
        ),
    };

    let mut outcome = KittyOutcome {
        actions: Vec::new(),
        replies: Vec::new(),
        changed: result.changed,
    };
    if let Some(action) = result.action {
        outcome.actions.push(action);
    }
    match result.reply {
        Some(Ok(id)) if quiet == 0 => outcome.replies.push(ok_reply(id)),
        Some(Err((id, failure))) if quiet < 2 => {
            outcome.replies.push(error_reply(id, failure));
        }
        _ => {}
    }
    outcome
}

/// Decodes a transmit or query command's image data.
fn decode_kitty_image(
    control: &Control,
    data: &[u8],
    limits: &Limits,
) -> Result<RgbaImage, Failure> {
    if let Some(medium) = control.medium
        && medium != b'd'
    {
        return Err(Failure::new("EBADF", "unsupported transmission medium"));
    }
    let compressed = match control.compression {
        None => None,
        Some(b'z') => Some(true),
        Some(_) => return Err(Failure::new("EINVAL", "unsupported compression")),
    };
    let format = control.format.unwrap_or(32);

    if data.is_empty() {
        return Err(Failure::new("EINVAL", "empty image payload"));
    }
    if data.len() > limits.max_payload_bytes {
        return Err(Failure::new(
            "ENOSPC",
            "payload exceeds maximum payload bytes",
        ));
    }

    match format {
        24 | 32 => decode_raw_image(control, data, limits, format, compressed == Some(true)),
        100 => decode_png_image(data, limits, compressed == Some(true)),
        _ => Err(Failure::new("EINVAL", "unsupported image format")),
    }
}

/// Decodes raw RGB or RGBA pixel data, optionally zlib-compressed.
fn decode_raw_image(
    control: &Control,
    data: &[u8],
    limits: &Limits,
    format: u32,
    compressed: bool,
) -> Result<RgbaImage, Failure> {
    let width = control.width;
    let height = control.height;
    if width == 0 || height == 0 {
        return Err(Failure::new("EINVAL", "zero image dimensions"));
    }
    if width > limits.max_dimension || height > limits.max_dimension {
        return Err(Failure::new(
            "ENOSPC",
            "image dimensions exceed maximum dimension",
        ));
    }

    let bytes_per_pixel = if format == 24 { 3u64 } else { 4u64 };
    let pixels_u64 = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or(Failure::new("EINVAL", "image dimensions overflow"))?;
    let rgba_bytes = pixels_u64
        .checked_mul(4)
        .ok_or(Failure::new("EINVAL", "image dimensions overflow"))?;
    if rgba_bytes > limits.max_image_bytes as u64 {
        return Err(Failure::new("ENOSPC", "image exceeds maximum image bytes"));
    }
    let raw_bytes = pixels_u64
        .checked_mul(bytes_per_pixel)
        .ok_or(Failure::new("EINVAL", "image dimensions overflow"))?;
    let raw_len =
        usize::try_from(raw_bytes).map_err(|_| Failure::new("EINVAL", "image size overflow"))?;
    let rgba_len =
        usize::try_from(rgba_bytes).map_err(|_| Failure::new("EINVAL", "image size overflow"))?;

    let max_decoded = if compressed {
        limits.max_payload_bytes
    } else {
        limits.max_payload_bytes.min(raw_len)
    };
    let decoded = decode_base64(data, max_decoded)
        .map_err(|_| Failure::new("EINVAL", "invalid base64 image payload"))?;
    let raw = if compressed {
        inflate_zlib(&decoded, raw_len)
            .map_err(|_| Failure::new("EINVAL", "invalid compressed image data"))?
    } else {
        decoded
    };
    if raw.len() != raw_len {
        return Err(Failure::new("EINVAL", "image data length mismatch"));
    }

    let pixels = if format == 24 {
        let mut output = Vec::new();
        output
            .try_reserve_exact(rgba_len)
            .map_err(|_| Failure::new("ENOSPC", "out of memory"))?;
        for pixel in raw.as_chunks::<3>().0 {
            output.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
        }
        output
    } else {
        raw
    };

    RgbaImage::new(width, height, pixels)
        .map_err(|_| Failure::new("EINVAL", "invalid image dimensions"))
}

/// Decodes a PNG image, optionally zlib-compressed.
fn decode_png_image(data: &[u8], limits: &Limits, compressed: bool) -> Result<RgbaImage, Failure> {
    let decoded = decode_base64(data, limits.max_payload_bytes)
        .map_err(|_| Failure::new("EINVAL", "invalid base64 PNG payload"))?;
    let png = if compressed {
        inflate_zlib(&decoded, limits.max_payload_bytes)
            .map_err(|_| Failure::new("EINVAL", "invalid compressed PNG data"))?
    } else {
        decoded
    };
    decode_png(&png, limits).map_err(map_image_error)
}

/// Maps a bounded decoder error to a short, static protocol failure.
fn map_image_error(error: GraphicsError) -> Failure {
    let message = error.message();
    if message.contains("limit")
        || message.contains("maximum")
        || message.contains("exceeds")
        || message.contains("bytes")
    {
        Failure::new("ENOSPC", "image exceeds configured limits")
    } else {
        Failure::new("EINVAL", "invalid image data")
    }
}

/// Builds a placement from control data, deriving omitted cell counts when the
/// image dimensions and cell dimensions are known.
fn build_placement(
    control: &Control,
    image: Option<&RgbaImage>,
    cell_width: u32,
    cell_height: u32,
) -> KittyPlacement {
    let mut cols = control.cols;
    let mut rows = control.rows;

    if let Some(image) = image {
        let width = u64::from(image.width);
        let height = u64::from(image.height);
        let cell_w = u64::from(cell_width);
        let cell_h = u64::from(cell_height);
        match (cols, rows) {
            (None, None) => {
                if cell_w > 0 {
                    cols = Some(clamp_u32(width.div_ceil(cell_w).max(1)));
                }
                if cell_h > 0 {
                    rows = Some(clamp_u32(height.div_ceil(cell_h).max(1)));
                }
            }
            (Some(c), None) => {
                if cell_w > 0 && cell_h > 0 {
                    let display_width = u64::from(c).saturating_mul(cell_w);
                    let display_height = display_width.saturating_mul(height).div_ceil(width);
                    rows = Some(clamp_u32(display_height.div_ceil(cell_h).max(1)));
                }
            }
            (None, Some(r)) => {
                if cell_w > 0 && cell_h > 0 {
                    let display_height = u64::from(r).saturating_mul(cell_h);
                    let display_width = display_height.saturating_mul(width).div_ceil(height);
                    cols = Some(clamp_u32(display_width.div_ceil(cell_w).max(1)));
                }
            }
            (Some(_), Some(_)) => {}
        }
    }

    KittyPlacement {
        id: control.placement_id,
        cols,
        rows,
        x: control.x,
        y: control.y,
        x_pixel: control.x_pixel,
        y_pixel: control.y_pixel,
        z: control.z,
    }
}

/// Clamps a derived cell count to the `u32` range.
fn clamp_u32(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// Processes `a=t` or `a=T`.
fn transmit(
    control: &Control,
    data: &[u8],
    limits: &Limits,
    cell_width: u32,
    cell_height: u32,
    display: bool,
) -> CommandResult {
    let id = control.image_id;
    let image = match decode_kitty_image(control, data, limits) {
        Ok(image) => image,
        Err(failure) => return CommandResult::error(id.unwrap_or(0), failure),
    };
    let placement = if display {
        Some(build_placement(
            control,
            Some(&image),
            cell_width,
            cell_height,
        ))
    } else {
        None
    };
    CommandResult {
        action: Some(KittyAction::Transmit {
            id,
            image,
            placement,
        }),
        reply: id.map(Ok),
        changed: true,
    }
}

/// Processes `a=p`.
fn place(control: &Control) -> CommandResult {
    let Some(image_id) = control.image_id else {
        return CommandResult::error(
            control.placement_id.unwrap_or(0),
            Failure::new("ENOENT", "image not found"),
        );
    };
    CommandResult {
        action: Some(KittyAction::Place {
            image_id,
            placement: build_placement(control, None, 0, 0),
        }),
        reply: Some(Ok(image_id)),
        changed: true,
    }
}

/// Processes `a=d`.
fn delete(control: &Control) -> CommandResult {
    let selector = control.delete.unwrap_or(b'a');
    let deletion = match selector {
        b'a' => KittyDelete::AllPlacements,
        b'A' => KittyDelete::All,
        b'i' | b'I' => match (control.image_id, control.placement_id) {
            (Some(_), Some(placement)) => KittyDelete::Placement(placement),
            (Some(image), None) => KittyDelete::Image(image),
            _ => KittyDelete::Ignore,
        },
        b'p' | b'P' => match control.placement_id {
            Some(placement) => KittyDelete::Placement(placement),
            None => KittyDelete::Ignore,
        },
        _ => KittyDelete::Ignore,
    };
    let changed = !matches!(deletion, KittyDelete::Ignore);
    CommandResult {
        action: Some(KittyAction::Delete(deletion)),
        reply: None,
        changed,
    }
}

/// Processes `a=q`.
fn query(control: &Control, data: &[u8], limits: &Limits) -> CommandResult {
    if !data.is_empty() && decode_kitty_image(control, data, limits).is_err() {
        return CommandResult::error(
            control.image_id.unwrap_or(0),
            Failure::new("EINVAL", "invalid query image data"),
        );
    }
    let id = control.image_id;
    CommandResult {
        action: Some(KittyAction::Query { id }),
        reply: Some(Ok(id.unwrap_or(0))),
        changed: false,
    }
}
