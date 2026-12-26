// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded sixel graphics decoding.
//!
//! The decoder accepts raw sixel payload data (the bytes between the `q`
//! introducer and the string terminator of a DECSIXEL sequence). It supports
//! color register selection and RGB definition, raster attributes, sixel
//! glyphs, repeat sequences, carriage return and line feed controls, and the
//! DECSIXEL P2 background/transparency selector.

use alloc::vec::Vec;

use crate::error::GraphicsError;
use crate::types::{Limits, RgbaImage};

/// Maximum number of addressable sixel color registers.
const MAX_COLOR_REGISTERS: usize = 1024;

/// Lowest sixel data character (`?`, value 0).
const SIXEL_MIN: u8 = 0x3F;

/// Highest sixel data character (`~`, value 63).
const SIXEL_MAX: u8 = 0x7E;

/// An opaque sixel palette color.
#[derive(Clone, Copy)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

impl Color {
    /// Default palette entry, matching the VT340 black color 0.
    const BLACK: Self = Self { r: 0, g: 0, b: 0 };
}

/// Shared state for both the validation pass and the drawing pass.
struct Decoder<'a> {
    bytes: &'a [u8],
    max_dimension: u64,
    registers: [Color; MAX_COLOR_REGISTERS],
    current: usize,
    x: u64,
    y: u64,
    drawn_width: u64,
    drawn_height: u64,
    declared_width: u64,
    declared_height: u64,
    work_budget: Option<u64>,
}

impl<'a> Decoder<'a> {
    fn new(bytes: &'a [u8], limits: &Limits) -> Self {
        Self {
            bytes,
            max_dimension: u64::from(limits.max_dimension),
            registers: [Color::BLACK; MAX_COLOR_REGISTERS],
            current: 0,
            x: 0,
            y: 0,
            drawn_width: 0,
            drawn_height: 0,
            declared_width: 0,
            declared_height: 0,
            work_budget: None,
        }
    }

    /// Parses the entire payload, optionally painting into `pixels`.
    ///
    /// When `pixels` is `None`, only syntax, numeric ranges and dimension
    /// limits are validated and the final extent is accumulated. When it is
    /// `Some`, the final canvas dimensions are `width` by `height` and drawing
    /// is clipped to them.
    fn run(
        &mut self,
        mut pixels: Option<&mut [u8]>,
        width: u64,
        height: u64,
    ) -> Result<(), GraphicsError> {
        let mut pos = 0usize;

        while pos < self.bytes.len() {
            let byte = self.bytes[pos];
            match byte {
                b'#' => {
                    pos += 1;
                    self.parse_color(&mut pos)?;
                }
                b'"' => {
                    pos += 1;
                    self.parse_raster(&mut pos)?;
                }
                b'!' => {
                    pos += 1;
                    let count = read_required(self.bytes, &mut pos, "sixel repeat count missing")?;
                    let count = u64::from(count.max(1));
                    let target = *self
                        .bytes
                        .get(pos)
                        .ok_or_else(|| GraphicsError::new("sixel repeat target missing"))?;
                    if !(SIXEL_MIN..=SIXEL_MAX).contains(&target) {
                        return Err(GraphicsError::new(
                            "sixel repeat target is not a sixel character",
                        ));
                    }
                    pos += 1;
                    self.draw_run(
                        count,
                        target - SIXEL_MIN,
                        pixels.as_deref_mut(),
                        width,
                        height,
                    )?;
                }
                b'$' => {
                    pos += 1;
                    self.x = 0;
                }
                b'-' => {
                    pos += 1;
                    self.x = 0;
                    self.y = self
                        .y
                        .checked_add(6)
                        .ok_or_else(|| GraphicsError::new("sixel cursor overflow"))?;
                }
                SIXEL_MIN..=SIXEL_MAX => {
                    pos += 1;
                    self.draw_run(1, byte - SIXEL_MIN, pixels.as_deref_mut(), width, height)?;
                }
                _ => return Err(GraphicsError::new("invalid byte in sixel payload")),
            }
        }

        Ok(())
    }

    /// Parses a color introducer: `#Pc` or `#Pc;2;r;g;b`.
    fn parse_color(&mut self, pos: &mut usize) -> Result<(), GraphicsError> {
        let register = read_required(self.bytes, pos, "sixel color index missing")?;
        let register = usize::try_from(register)
            .ok()
            .filter(|&index| index < MAX_COLOR_REGISTERS)
            .ok_or_else(|| GraphicsError::new("sixel color register out of range"))?;

        if self.bytes.get(*pos) == Some(&b';') {
            *pos += 1;
            let space = read_required(self.bytes, pos, "sixel color space missing")?;
            expect_semicolon(self.bytes, pos)?;
            if space != 2 {
                return Err(GraphicsError::new(
                    "unsupported sixel color coordinate system",
                ));
            }
            let r = read_component(self.bytes, pos)?;
            expect_semicolon(self.bytes, pos)?;
            let g = read_component(self.bytes, pos)?;
            expect_semicolon(self.bytes, pos)?;
            let b = read_component(self.bytes, pos)?;
            if self.bytes.get(*pos) == Some(&b';') {
                return Err(GraphicsError::new("too many sixel color parameters"));
            }
            self.registers[register] = Color { r, g, b };
        }

        self.current = register;
        Ok(())
    }

    /// Parses raster attributes: `"Pan;Pad;Ph;Pv`.
    fn parse_raster(&mut self, pos: &mut usize) -> Result<(), GraphicsError> {
        let _pan = read_required(self.bytes, pos, "sixel raster pan missing")?;
        expect_semicolon(self.bytes, pos)?;
        let _pad = read_required(self.bytes, pos, "sixel raster pad missing")?;
        expect_semicolon(self.bytes, pos)?;
        let ph = u64::from(read_required(
            self.bytes,
            pos,
            "sixel raster width missing",
        )?);
        expect_semicolon(self.bytes, pos)?;
        let pv = u64::from(read_required(
            self.bytes,
            pos,
            "sixel raster height missing",
        )?);
        if self.bytes.get(*pos) == Some(&b';') {
            return Err(GraphicsError::new("too many sixel raster parameters"));
        }
        if ph > self.max_dimension || pv > self.max_dimension {
            return Err(GraphicsError::new(
                "sixel raster dimensions exceed maximum dimension",
            ));
        }

        self.declared_width = ph;
        self.declared_height = pv;
        Ok(())
    }

    /// Advances `count` columns painting one sixel glyph value.
    fn draw_run(
        &mut self,
        count: u64,
        bits: u8,
        pixels: Option<&mut [u8]>,
        width: u64,
        height: u64,
    ) -> Result<(), GraphicsError> {
        let x_end = self
            .x
            .checked_add(count)
            .ok_or_else(|| GraphicsError::new("sixel cursor x overflow"))?;
        let band_end = self
            .y
            .checked_add(6)
            .ok_or_else(|| GraphicsError::new("sixel cursor y overflow"))?;
        if x_end > self.max_dimension || band_end > self.max_dimension {
            return Err(GraphicsError::new("sixel image exceeds maximum dimension"));
        }

        self.drawn_width = self.drawn_width.max(x_end);
        self.drawn_height = self.drawn_height.max(band_end);

        if let Some(buffer) = pixels {
            let column_start = self.x.min(width);
            let column_end = x_end.min(width);
            let columns = column_end.saturating_sub(column_start);
            let row_limit = band_end.min(height);

            let mut visible_rows = 0u64;
            let mut scan_bits = bits;
            while scan_bits != 0 {
                let bit = u64::from(scan_bits.trailing_zeros());
                scan_bits &= scan_bits - 1;
                if self.y + bit < row_limit {
                    visible_rows += 1;
                }
            }

            let cost = columns.saturating_mul(visible_rows);
            if cost > 0 {
                if let Some(budget) = self.work_budget.as_mut() {
                    if *budget < cost {
                        return Err(GraphicsError::new("sixel drawing exceeds work budget"));
                    }
                    *budget -= cost;
                }

                let color = self.registers[self.current];
                let color_pixel = [color.r, color.g, color.b, 255];
                let mut remaining = bits;
                while remaining != 0 {
                    let bit = u64::from(remaining.trailing_zeros());
                    remaining &= remaining - 1;
                    let row = self.y + bit;
                    if row < row_limit && column_start < column_end {
                        let row_start = usize::try_from(row * width)
                            .ok()
                            .and_then(|offset| offset.checked_mul(4))
                            .ok_or_else(|| GraphicsError::new("sixel pixel offset overflow"))?;
                        for column in column_start..column_end {
                            let column = usize::try_from(column)
                                .map_err(|_| GraphicsError::new("sixel pixel offset overflow"))?;
                            let offset = row_start + column * 4;
                            if let Some(target) = buffer.get_mut(offset..offset + 4) {
                                target.copy_from_slice(&color_pixel);
                            }
                        }
                    }
                }
            }
        }

        self.x = x_end;
        Ok(())
    }
}

/// Reads an unsigned decimal integer without leading separators.
///
/// Returns `Ok(None)` when the current byte is not an ASCII digit and `Err`
/// when the value does not fit in a `u32`.
fn read_number(bytes: &[u8], pos: &mut usize) -> Result<Option<u32>, GraphicsError> {
    let start = *pos;
    let mut value: u32 = 0;

    while let Some(&byte) = bytes.get(*pos) {
        if !byte.is_ascii_digit() {
            break;
        }
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add(u32::from(byte - b'0')))
            .ok_or_else(|| GraphicsError::new("sixel number exceeds 32-bit range"))?;
        *pos += 1;
    }

    if *pos == start {
        Ok(None)
    } else {
        Ok(Some(value))
    }
}

/// Reads a required decimal integer or reports `message`.
fn read_required(
    bytes: &[u8],
    pos: &mut usize,
    message: &'static str,
) -> Result<u32, GraphicsError> {
    read_number(bytes, pos)?.ok_or_else(|| GraphicsError::new(message))
}

/// Consumes a `;` separator or fails.
fn expect_semicolon(bytes: &[u8], pos: &mut usize) -> Result<(), GraphicsError> {
    if bytes.get(*pos) == Some(&b';') {
        *pos += 1;
        Ok(())
    } else {
        Err(GraphicsError::new(
            "sixel parameter missing semicolon separator",
        ))
    }
}

/// Reads one `0..=100` RGB component and scales it to `0..=255`.
fn read_component(bytes: &[u8], pos: &mut usize) -> Result<u8, GraphicsError> {
    let value = read_required(bytes, pos, "sixel color component missing")?;
    if value > 100 {
        return Err(GraphicsError::new(
            "sixel color component must be within 0..=100",
        ));
    }
    Ok(((value * 255 + 50) / 100) as u8)
}

/// Decodes a sixel payload into an RGBA image.
///
/// `params` are the DECSIXEL introducer parameters `[P1, P2, P3]`. `P2 == 1`
/// selects a transparent background; every other value fills unpainted pixels
/// with the final value of color register 0 (black unless redefined). Sixel
/// color components in `#Pc;2;r;g;b` are in `0..=100` and are rounded to
/// `0..=255`. Raster attributes (`"Pan;Pad;Ph;Pv`) with non-zero `Ph`/`Pv`
/// declare the canvas size and clip drawing to it; otherwise the canvas is the
/// extent reached by sixel data, with each sixel band being six pixels tall.
///
/// All syntax, numeric ranges, repeats, image dimensions and image byte size
/// are validated before the pixel buffer is allocated. Repeated glyphs are
/// bounded by `limits.max_dimension`, payload length is bounded by
/// `limits.max_payload_bytes`, and total pixel writes are bounded relative to
/// the allocated image size.
///
/// # Errors
///
/// Returns [`GraphicsError`] for malformed payload bytes or parameters,
/// unsupported color specifications, zero-sized images, or inputs that exceed
/// the provided [`Limits`].
pub fn decode_sixel(
    params: [u32; 3],
    payload: &[u8],
    limits: &Limits,
) -> Result<RgbaImage, GraphicsError> {
    if payload.len() > limits.max_payload_bytes {
        return Err(GraphicsError::new(
            "sixel payload exceeds maximum payload bytes",
        ));
    }

    let transparent = params[1] == 1;

    // First pass: validate syntax and limits without allocating pixel storage.
    let mut scan = Decoder::new(payload, limits);
    scan.run(None, 0, 0)?;

    let width = if scan.declared_width > 0 {
        scan.declared_width
    } else {
        scan.drawn_width
    };
    let height = if scan.declared_height > 0 {
        scan.declared_height
    } else {
        scan.drawn_height
    };

    if width == 0 || height == 0 {
        return Err(GraphicsError::new("sixel image has zero dimensions"));
    }

    let max_dimension = u64::from(limits.max_dimension);
    if width > max_dimension || height > max_dimension {
        return Err(GraphicsError::new(
            "sixel dimensions exceed maximum dimension",
        ));
    }

    let total_bytes = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("sixel image size overflow"))?;
    if total_bytes > limits.max_image_bytes as u64 {
        return Err(GraphicsError::new(
            "sixel image exceeds maximum image bytes",
        ));
    }
    let pixel_len = usize::try_from(total_bytes)
        .map_err(|_| GraphicsError::new("sixel image exceeds addressable size"))?;

    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(pixel_len)
        .map_err(|_| GraphicsError::new("sixel image allocation failed"))?;
    pixels.resize(pixel_len, 0);

    // Second pass: replay the validated payload onto the allocated canvas.
    let mut paint = Decoder::new(payload, limits);
    paint.work_budget = Some(total_bytes);
    paint.run(Some(&mut pixels), width, height)?;

    if !transparent {
        let background = paint.registers[0];
        let background_pixel = [background.r, background.g, background.b, 255];
        for pixel in pixels.as_chunks_mut::<4>().0 {
            if pixel[3] == 0 {
                *pixel = background_pixel;
            }
        }
    }

    let width = u32::try_from(width)
        .map_err(|_| GraphicsError::new("sixel width exceeds addressable size"))?;
    let height = u32::try_from(height)
        .map_err(|_| GraphicsError::new("sixel height exceeds addressable size"))?;

    RgbaImage::new(width, height, pixels)
}
