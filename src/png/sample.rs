// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG sample-to-RGBA8 conversion for each supported color format.

use super::bytes::error;
use super::header::Header;
use crate::error::GraphicsError;

pub(super) fn convert_sample(
    header: &Header,
    sample: &[u8],
    palette: Option<&[[u8; 4]]>,
    trns_gray: Option<u16>,
    trns_rgb: Option<(u16, u16, u16)>,
) -> Result<[u8; 4], GraphicsError> {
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
    Ok(rgba)
}
