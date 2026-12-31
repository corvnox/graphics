// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame rectangle pixel writing and alpha blending.

use super::rect::Rect;

/// Writes a `width x height` RGBA rectangle into destination pixel data.
pub(crate) fn write_rect(
    dest_pixels: &mut [u8],
    dest_width: u32,
    dest: Rect,
    source_pixels: &[u8],
    overwrite: bool,
) {
    let row_bytes = dest.width as usize * 4;
    for row in 0..dest.height {
        let source_start = row as usize * row_bytes;
        let dest_start = ((dest.y + row) as usize * dest_width as usize + dest.x as usize) * 4;
        let dest_end = dest_start + row_bytes;
        let Some(dest_row) = dest_pixels.get_mut(dest_start..dest_end) else {
            continue;
        };
        let Some(source_row) = source_pixels.get(source_start..source_start + row_bytes) else {
            continue;
        };
        for (dest, source) in dest_row
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(source_row.as_chunks::<4>().0)
        {
            if overwrite {
                dest.copy_from_slice(source);
            } else {
                blend_pixel(dest, source);
            }
        }
    }
}

/// Alpha blends one straight-alpha RGBA pixel onto another.
fn blend_pixel(dest: &mut [u8; 4], source: &[u8; 4]) {
    let source_alpha = u32::from(source[3]);
    if source_alpha == 255 {
        dest.copy_from_slice(source);
        return;
    }
    if source_alpha == 0 {
        return;
    }
    let inverse = 255 - source_alpha;
    let dest_alpha = u32::from(dest[3]);
    let out_alpha_scaled = source_alpha * 255 + dest_alpha * inverse;
    for channel in 0..3 {
        let numerator = u32::from(source[channel]) * source_alpha * 255
            + u32::from(dest[channel]) * dest_alpha * inverse;
        dest[channel] = (numerator / out_alpha_scaled) as u8;
    }
    dest[3] = ((out_alpha_scaled + 127) / 255).min(255) as u8;
}
