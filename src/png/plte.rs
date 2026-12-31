// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG `PLTE` palette chunk handling.

use alloc::vec::Vec;

use super::bytes::error;
use super::state::DecodeState;
use crate::error::GraphicsError;

pub(super) fn apply(data: &[u8], state: &mut DecodeState) -> Result<(), GraphicsError> {
    let current = state
        .header
        .as_ref()
        .ok_or_else(|| error("PNG chunk appears before IHDR"))?;
    if state.seen_idat {
        return Err(error("PNG PLTE chunk must precede IDAT"));
    }
    if state.palette.is_some() {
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
    state.palette = Some(colors);
    Ok(())
}
