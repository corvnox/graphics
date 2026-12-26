// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded PNG (ISO/IEC 15948) decoding to RGBA8.
//!
//! The decoder supports non-interlaced PNG images with 8-bit or 16-bit
//! samples and color types 0 (grayscale), 2 (truecolor), 3 (indexed),
//! 4 (grayscale with alpha) and 6 (truecolor with alpha). Chunk CRCs are
//! verified, multiple consecutive `IDAT` chunks are concatenated and inflated
//! with the bounded zlib decoder, and unknown critical chunks are rejected.

use alloc::vec::Vec;

use crate::error::GraphicsError;
use crate::types::{Limits, RgbaImage};
use crate::zlib::inflate_zlib;

/// The eight-byte PNG file signature.
const SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// Builds a [`GraphicsError`] with a static message.
fn error(message: &'static str) -> GraphicsError {
    GraphicsError::new(message)
}

/// Computes the PNG CRC-32 table for the reflected IEEE polynomial.
const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0usize;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 != 0 {
                0xEDB8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

/// CRC-32 lookup table used for PNG chunk checksums.
static CRC_TABLE: [u32; 256] = crc_table();

/// Computes the PNG CRC-32 checksum of `bytes`.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        let index = ((crc ^ u32::from(byte)) & 0xFF) as usize;
        crc = CRC_TABLE[index] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// Reads a big-endian `u16` at `offset`, returning an error when out of bounds.
fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, GraphicsError> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| error("PNG offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| error("PNG data is truncated"))?;
    let array: [u8; 2] = slice
        .try_into()
        .map_err(|_| error("PNG data is truncated"))?;
    Ok(u16::from_be_bytes(array))
}

/// Reads a big-endian `u32` at `offset`, returning an error when out of bounds.
fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, GraphicsError> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| error("PNG offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| error("PNG data is truncated"))?;
    let array: [u8; 4] = slice
        .try_into()
        .map_err(|_| error("PNG data is truncated"))?;
    Ok(u32::from_be_bytes(array))
}

/// Validated PNG image header fields needed by later decoding stages.
struct Header {
    /// Image width in pixels.
    width: u32,
    /// Image height in pixels.
    height: u32,
    /// Image width as an addressable `usize`.
    width_px: usize,
    /// Image height as an addressable `usize`.
    height_px: usize,
    /// Bits per sample (8 or 16).
    bit_depth: u8,
    /// PNG color type.
    color_type: u8,
    /// Bytes per pixel, used as the filter stride.
    bpp: usize,
    /// Filtered bytes in one scanline, excluding the filter byte.
    row_bytes: usize,
    /// Scanline stride including the leading filter byte.
    stride: usize,
    /// Expected inflated data length for all filtered scanlines.
    raw_len: usize,
    /// Expected RGBA8 output length.
    out_len: usize,
}

/// Parses and validates a 13-byte `IHDR` chunk payload against `limits`.
fn parse_ihdr(data: &[u8], limits: &Limits) -> Result<Header, GraphicsError> {
    if data.len() != 13 {
        return Err(error("PNG IHDR chunk must be 13 bytes"));
    }

    let width = read_u32(data, 0)?;
    let height = read_u32(data, 4)?;
    let bit_depth = data[8];
    let color_type = data[9];
    let compression = data[10];
    let filter_method = data[11];
    let interlace = data[12];

    if width == 0 || height == 0 {
        return Err(error("PNG dimensions must be non-zero"));
    }
    if width > limits.max_dimension || height > limits.max_dimension {
        return Err(error("PNG dimensions exceed maximum dimension"));
    }
    if compression != 0 {
        return Err(error("unsupported PNG compression method"));
    }
    if filter_method != 0 {
        return Err(error("unsupported PNG filter method"));
    }
    if interlace != 0 {
        return Err(error("PNG interlacing is not supported"));
    }

    let channels = match (color_type, bit_depth) {
        (0, 8 | 16) => 1usize,
        (2, 8 | 16) => 3,
        (3, 8) => 1,
        (3, 16) => return Err(error("16-bit palette PNG is not supported")),
        (4, 8 | 16) => 2,
        (6, 8 | 16) => 4,
        (_, 8 | 16) => return Err(error("unsupported PNG color type")),
        _ => return Err(error("unsupported PNG bit depth")),
    };

    let bytes_per_sample = usize::from(bit_depth / 8);
    let bpp = channels * bytes_per_sample;
    let bpp_u64 = u64::try_from(bpp).map_err(|_| error("PNG pixel size overflow"))?;
    let width_u64 = u64::from(width);
    let height_u64 = u64::from(height);

    let row_bytes_u64 = width_u64
        .checked_mul(bpp_u64)
        .ok_or_else(|| error("PNG row size overflow"))?;
    let raw_len_u64 = row_bytes_u64
        .checked_add(1)
        .and_then(|stride| stride.checked_mul(height_u64))
        .ok_or_else(|| error("PNG image data size overflow"))?;
    let out_u64 = width_u64
        .checked_mul(height_u64)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| error("PNG image size overflow"))?;
    if out_u64 > limits.max_image_bytes as u64 {
        return Err(error("PNG image exceeds maximum image bytes"));
    }

    let out_len =
        usize::try_from(out_u64).map_err(|_| error("PNG image exceeds addressable size"))?;
    let row_bytes =
        usize::try_from(row_bytes_u64).map_err(|_| error("PNG row exceeds addressable size"))?;
    let raw_len = usize::try_from(raw_len_u64)
        .map_err(|_| error("PNG image data exceeds addressable size"))?;
    let width_px =
        usize::try_from(width).map_err(|_| error("PNG image exceeds addressable size"))?;
    let height_px =
        usize::try_from(height).map_err(|_| error("PNG image exceeds addressable size"))?;
    let stride = row_bytes
        .checked_add(1)
        .ok_or_else(|| error("PNG row size overflow"))?;

    Ok(Header {
        width,
        height,
        width_px,
        height_px,
        bit_depth,
        color_type,
        bpp,
        row_bytes,
        stride,
        raw_len,
        out_len,
    })
}

/// Paeth filter predictor from the PNG specification.
fn paeth(left: u8, up: u8, upper_left: u8) -> u8 {
    let prediction = i32::from(left) + i32::from(up) - i32::from(upper_left);
    let left_distance = (prediction - i32::from(left)).abs();
    let up_distance = (prediction - i32::from(up)).abs();
    let diagonal_distance = (prediction - i32::from(upper_left)).abs();
    if left_distance <= up_distance && left_distance <= diagonal_distance {
        left
    } else if up_distance <= diagonal_distance {
        up
    } else {
        upper_left
    }
}

/// Reverses PNG scanline filtering in place on the inflated image data.
fn unfilter(mut raw: Vec<u8>, header: &Header) -> Result<Vec<u8>, GraphicsError> {
    let stride = header.stride;
    let row_bytes = header.row_bytes;
    let bpp = header.bpp;

    for y in 0..header.height_px {
        let row_start = y
            .checked_mul(stride)
            .ok_or_else(|| error("PNG scanline offset overflow"))?;
        let row_end = row_start
            .checked_add(stride)
            .ok_or_else(|| error("PNG scanline offset overflow"))?;
        if row_end > raw.len() {
            return Err(error("PNG scanline data is truncated"));
        }

        let filter = raw[row_start];
        let data_start = row_start + 1;
        let previous = if y > 0 {
            Some(data_start - stride)
        } else {
            None
        };

        match filter {
            0 => {}
            1 => {
                for index in bpp..row_bytes {
                    let left = raw[data_start + index - bpp];
                    let current = raw[data_start + index];
                    raw[data_start + index] = current.wrapping_add(left);
                }
            }
            2 => {
                if let Some(previous) = previous {
                    for index in 0..row_bytes {
                        let up = raw[previous + index];
                        let current = raw[data_start + index];
                        raw[data_start + index] = current.wrapping_add(up);
                    }
                }
            }
            3 => {
                for index in 0..row_bytes {
                    let left = if index >= bpp {
                        raw[data_start + index - bpp]
                    } else {
                        0
                    };
                    let up = previous.map_or(0, |start| raw[start + index]);
                    let average = ((u16::from(left) + u16::from(up)) / 2) as u8;
                    let current = raw[data_start + index];
                    raw[data_start + index] = current.wrapping_add(average);
                }
            }
            4 => {
                for index in 0..row_bytes {
                    let left = if index >= bpp {
                        raw[data_start + index - bpp]
                    } else {
                        0
                    };
                    let up = previous.map_or(0, |start| raw[start + index]);
                    let upper_left = if index >= bpp {
                        previous.map_or(0, |start| raw[start + index - bpp])
                    } else {
                        0
                    };
                    let predictor = paeth(left, up, upper_left);
                    let current = raw[data_start + index];
                    raw[data_start + index] = current.wrapping_add(predictor);
                }
            }
            _ => return Err(error("PNG scanline filter type is invalid")),
        }
    }

    Ok(raw)
}

/// Expands unfiltered PNG pixel data into straight-alpha RGBA8.
fn convert_to_rgba(
    raw: &[u8],
    header: &Header,
    palette: Option<&[[u8; 4]]>,
    trns_gray: Option<u16>,
    trns_rgb: Option<(u16, u16, u16)>,
) -> Result<Vec<u8>, GraphicsError> {
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(header.out_len)
        .map_err(|_| error("PNG image allocation failed"))?;
    pixels.resize(header.out_len, 0);

    let mut out = 0usize;
    for y in 0..header.height_px {
        let row_start = y * header.stride + 1;
        for x in 0..header.width_px {
            let start = row_start + x * header.bpp;
            let sample = &raw[start..start + header.bpp];
            let rgba = match (header.color_type, header.bit_depth) {
                (0, 8) => {
                    let gray = sample[0];
                    let alpha = if trns_gray == Some(u16::from(gray)) {
                        0
                    } else {
                        255
                    };
                    [gray, gray, gray, alpha]
                }
                (0, 16) => {
                    let value = u16::from_be_bytes([sample[0], sample[1]]);
                    let gray = (value >> 8) as u8;
                    let alpha = if trns_gray == Some(value) { 0 } else { 255 };
                    [gray, gray, gray, alpha]
                }
                (2, 8) => {
                    let red = sample[0];
                    let green = sample[1];
                    let blue = sample[2];
                    let key = (u16::from(red), u16::from(green), u16::from(blue));
                    let alpha = if trns_rgb == Some(key) { 0 } else { 255 };
                    [red, green, blue, alpha]
                }
                (2, 16) => {
                    let red = u16::from_be_bytes([sample[0], sample[1]]);
                    let green = u16::from_be_bytes([sample[2], sample[3]]);
                    let blue = u16::from_be_bytes([sample[4], sample[5]]);
                    let alpha = if trns_rgb == Some((red, green, blue)) {
                        0
                    } else {
                        255
                    };
                    [
                        (red >> 8) as u8,
                        (green >> 8) as u8,
                        (blue >> 8) as u8,
                        alpha,
                    ]
                }
                (3, 8) => {
                    let index = usize::from(sample[0]);
                    let color = palette
                        .and_then(|colors| colors.get(index))
                        .ok_or_else(|| error("PNG palette index is out of range"))?;
                    *color
                }
                (4, 8) => {
                    let gray = sample[0];
                    [gray, gray, gray, sample[1]]
                }
                (4, 16) => {
                    let gray = (u16::from_be_bytes([sample[0], sample[1]]) >> 8) as u8;
                    let alpha = (u16::from_be_bytes([sample[2], sample[3]]) >> 8) as u8;
                    [gray, gray, gray, alpha]
                }
                (6, 8) => [sample[0], sample[1], sample[2], sample[3]],
                (6, 16) => [sample[0], sample[2], sample[4], sample[6]],
                _ => return Err(error("unsupported PNG color format")),
            };

            let end = out + 4;
            let destination = pixels
                .get_mut(out..end)
                .ok_or_else(|| error("PNG pixel output overflow"))?;
            destination.copy_from_slice(&rgba);
            out = end;
        }
    }

    Ok(pixels)
}

/// Decodes a PNG image into an RGBA8 image.
///
/// The decoder verifies the PNG signature and every chunk CRC-32, requires
/// `IHDR` first and `IEND` last, ignores unknown ancillary chunks, rejects
/// unknown critical chunks, enforces chunk ordering for `PLTE`, `tRNS` and
/// `IDAT`, and rejects non-zero interlace methods. Multiple consecutive `IDAT`
/// chunks are concatenated and inflated with [`inflate_zlib`] bounded to the
/// exact expected scanline byte count. Supported bit depths are 8 and 16 for
/// color types 0, 2, 4 and 6, and 8 for color type 3. All scanline filters
/// (0 through 4) are supported. Sixteen-bit samples are reduced to 8 bits by
/// keeping the most significant byte; `tRNS` comparisons use full samples.
///
/// Dimensions and the RGBA byte quota are validated from `IHDR` before image
/// data or pixel buffers are allocated. The encoded payload length is bounded
/// by `limits.max_payload_bytes`, dimensions by `limits.max_dimension`, and
/// the RGBA8 output size by `limits.max_image_bytes`.
///
/// # Errors
///
/// Returns [`GraphicsError`] when the signature, chunk structure, CRC,
/// header, palette, transparency, compressed image data, filter bytes or
/// decompressed byte count are invalid or unsupported, or when the input
/// exceeds the provided [`Limits`].
pub fn decode_png(input: &[u8], limits: &Limits) -> Result<RgbaImage, GraphicsError> {
    if input.len() > limits.max_payload_bytes {
        return Err(error("PNG payload exceeds maximum payload bytes"));
    }
    if input.len() < SIGNATURE.len() {
        return Err(error("PNG signature is truncated"));
    }
    if input[..SIGNATURE.len()] != SIGNATURE {
        return Err(error("invalid PNG signature"));
    }

    let mut pos = SIGNATURE.len();
    let mut saw_chunk = false;
    let mut header: Option<Header> = None;
    let mut palette: Option<Vec<[u8; 4]>> = None;
    let mut trns_gray: Option<u16> = None;
    let mut trns_rgb: Option<(u16, u16, u16)> = None;
    let mut has_trns = false;
    let mut idat: Vec<u8> = Vec::new();
    let mut seen_idat = false;
    let mut idat_closed = false;
    let mut seen_iend = false;

    while pos < input.len() {
        if input.len() - pos < 8 {
            return Err(error("PNG chunk header is truncated"));
        }
        let length_u32 = read_u32(input, pos)?;
        let length = usize::try_from(length_u32)
            .map_err(|_| error("PNG chunk length exceeds addressable size"))?;
        let kind: [u8; 4] = input[pos + 4..pos + 8]
            .try_into()
            .map_err(|_| error("PNG chunk header is truncated"))?;
        if !kind.iter().all(|byte| byte.is_ascii_alphabetic()) {
            return Err(error("PNG chunk type is invalid"));
        }
        if !saw_chunk && kind != *b"IHDR" {
            return Err(error("PNG must begin with an IHDR chunk"));
        }
        saw_chunk = true;

        let data_start = pos + 8;
        let data_end = data_start
            .checked_add(length)
            .ok_or_else(|| error("PNG chunk length overflow"))?;
        let crc_end = data_end
            .checked_add(4)
            .ok_or_else(|| error("PNG chunk length overflow"))?;
        if crc_end > input.len() {
            return Err(error("PNG chunk is truncated"));
        }
        let expected_crc = read_u32(input, data_end)?;
        if crc32(&input[pos + 4..data_end]) != expected_crc {
            return Err(error("PNG chunk CRC mismatch"));
        }
        let data = &input[data_start..data_end];
        pos = crc_end;

        if seen_idat && kind != *b"IDAT" {
            idat_closed = true;
        }

        if kind == *b"IHDR" {
            if header.is_some() {
                return Err(error("duplicate PNG IHDR chunk"));
            }
            header = Some(parse_ihdr(data, limits)?);
        } else if kind == *b"PLTE" {
            let current = header
                .as_ref()
                .ok_or_else(|| error("PNG chunk appears before IHDR"))?;
            if seen_idat {
                return Err(error("PNG PLTE chunk must precede IDAT"));
            }
            if palette.is_some() {
                return Err(error("duplicate PNG PLTE chunk"));
            }
            if current.color_type == 0 || current.color_type == 4 {
                return Err(error("PNG PLTE chunk is invalid for grayscale color type"));
            }
            if data.is_empty() || !data.len().is_multiple_of(3) || data.len() > 768 {
                return Err(error("invalid PNG PLTE chunk length"));
            }
            let entries = data.len() / 3;
            let mut colors = Vec::new();
            colors
                .try_reserve_exact(entries)
                .map_err(|_| error("PNG palette allocation failed"))?;
            for entry in data.as_chunks::<3>().0 {
                colors.push([entry[0], entry[1], entry[2], 255]);
            }
            palette = Some(colors);
        } else if kind == *b"tRNS" {
            let current = header
                .as_ref()
                .ok_or_else(|| error("PNG chunk appears before IHDR"))?;
            if seen_idat {
                return Err(error("PNG tRNS chunk must precede IDAT"));
            }
            if has_trns {
                return Err(error("duplicate PNG tRNS chunk"));
            }
            match current.color_type {
                0 => {
                    if data.len() != 2 {
                        return Err(error("PNG tRNS chunk for grayscale must be 2 bytes"));
                    }
                    let value = read_u16(data, 0)?;
                    if current.bit_depth == 8 && value > 0xFF {
                        return Err(error("PNG tRNS sample exceeds 8-bit range"));
                    }
                    trns_gray = Some(value);
                }
                2 => {
                    if data.len() != 6 {
                        return Err(error("PNG tRNS chunk for truecolor must be 6 bytes"));
                    }
                    let red = read_u16(data, 0)?;
                    let green = read_u16(data, 2)?;
                    let blue = read_u16(data, 4)?;
                    if current.bit_depth == 8 && (red > 0xFF || green > 0xFF || blue > 0xFF) {
                        return Err(error("PNG tRNS sample exceeds 8-bit range"));
                    }
                    trns_rgb = Some((red, green, blue));
                }
                3 => {
                    let Some(colors) = palette.as_mut() else {
                        return Err(error("PNG indexed tRNS chunk requires PLTE"));
                    };
                    if data.is_empty() || data.len() > colors.len() {
                        return Err(error("PNG tRNS chunk does not match palette length"));
                    }
                    for (color, alpha) in colors.iter_mut().zip(data.iter()) {
                        color[3] = *alpha;
                    }
                }
                _ => return Err(error("PNG tRNS chunk is invalid for color type with alpha")),
            }
            has_trns = true;
        } else if kind == *b"IDAT" {
            if idat_closed {
                return Err(error("PNG IDAT chunks must be consecutive"));
            }
            let current = header
                .as_ref()
                .ok_or_else(|| error("PNG chunk appears before IHDR"))?;
            if !seen_idat && current.color_type == 3 && palette.is_none() {
                return Err(error("PNG indexed image requires PLTE before IDAT"));
            }
            idat.try_reserve(data.len())
                .map_err(|_| error("PNG image data allocation failed"))?;
            idat.extend_from_slice(data);
            seen_idat = true;
        } else if kind == *b"IEND" {
            if !data.is_empty() {
                return Err(error("PNG IEND chunk must be empty"));
            }
            if !seen_idat {
                return Err(error("PNG is missing IDAT chunks"));
            }
            seen_iend = true;
            break;
        } else if kind[0].is_ascii_uppercase() {
            return Err(error("unknown critical PNG chunk"));
        }
        // Unknown ancillary chunks are ignored.
    }

    if !seen_iend {
        return Err(error("PNG is missing IEND chunk"));
    }
    if pos != input.len() {
        return Err(error("trailing data after PNG IEND chunk"));
    }
    let header = header.ok_or_else(|| error("PNG is missing IHDR chunk"))?;
    if header.color_type == 3 && palette.is_none() {
        return Err(error("PNG indexed image is missing PLTE chunk"));
    }
    if !seen_idat {
        return Err(error("PNG is missing IDAT chunks"));
    }

    let raw = inflate_zlib(&idat, header.raw_len)?;
    if raw.len() != header.raw_len {
        return Err(error("PNG decompressed image data has unexpected length"));
    }
    let raw = unfilter(raw, &header)?;
    let pixels = convert_to_rgba(&raw, &header, palette.as_deref(), trns_gray, trns_rgb)?;
    RgbaImage::new(header.width, header.height, pixels)
}
