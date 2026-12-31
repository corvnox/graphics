// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG `tRNS` transparency chunk handling.

use super::bytes::{error, read_u16};
use super::state::DecodeState;
use crate::error::GraphicsError;

pub(super) fn apply(data: &[u8], state: &mut DecodeState) -> Result<(), GraphicsError> {
    let current = state
        .header
        .as_ref()
        .ok_or_else(|| error("PNG chunk appears before IHDR"))?;
    if state.seen_idat {
        return Err(error("PNG tRNS chunk must precede IDAT"));
    }
    if state.has_trns {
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
            state.trns_gray = Some(value);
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
            state.trns_rgb = Some((red, green, blue));
        }
        3 => {
            let Some(colors) = state.palette.as_mut() else {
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
    state.has_trns = true;
    Ok(())
}
