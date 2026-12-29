// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame rectangle pixel composition and stateless time-based frame selection.

use alloc::vec::Vec;

use super::state::GraphicsStore;
use crate::error::GraphicsError;
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Deterministically selects the animation frame displayed at `time_ms`.
    ///
    /// This stateless query cycles through all frames with positive gaps
    /// starting from frame 1 at time zero; gapless frames are skipped. It does
    /// not mutate playback state, loop counters or LRU order. Use
    /// [`GraphicsStore::tick_ms`] for stateful stop/loading/loop playback.
    pub fn image_frame(&self, id: u32, time_ms: u64) -> Option<&RgbaImage> {
        let entry = self.images.get(&id)?;
        let first = entry
            .frames
            .get(&1)
            .or_else(|| entry.frames.values().next())?;
        if entry.frames.len() <= 1 {
            return Some(&first.image);
        }
        let cycle = entry
            .frames
            .values()
            .filter(|frame| frame.gap_ms > 0)
            .fold(0u64, |total, frame| {
                total.saturating_add(frame.gap_ms as u64)
            });
        if cycle == 0 {
            return Some(&first.image);
        }
        let mut remaining = time_ms % cycle;
        for frame in entry.frames.values() {
            if frame.gap_ms <= 0 {
                continue;
            }
            let gap = frame.gap_ms as u64;
            if remaining < gap {
                return Some(&frame.image);
            }
            remaining -= gap;
        }
        Some(&first.image)
    }
}

/// A pixel rectangle inside an image or frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) width: u32,
    pub(super) height: u32,
}

/// Returns true when the rectangle fits inside `image_width x image_height`.
pub(super) fn rect_in_bounds(image_width: u32, image_height: u32, rect: Rect) -> bool {
    rect.width != 0
        && rect.height != 0
        && rect
            .x
            .checked_add(rect.width)
            .is_some_and(|right| right <= image_width)
        && rect
            .y
            .checked_add(rect.height)
            .is_some_and(|bottom| bottom <= image_height)
}

/// Allocates a canvas filled with a `0xRRGGBBAA` background color.
pub(super) fn background_canvas(
    width: u32,
    height: u32,
    color: u32,
) -> Result<RgbaImage, GraphicsError> {
    let pixels_u64 = u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("image dimensions exceed addressable size"))?;
    let len = usize::try_from(pixels_u64)
        .map_err(|_| GraphicsError::new("image dimensions exceed addressable size"))?;
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(len)
        .map_err(|_| GraphicsError::new("out of memory"))?;
    let rgba = [
        (color >> 24) as u8,
        (color >> 16) as u8,
        (color >> 8) as u8,
        color as u8,
    ];
    for _ in 0..(len / 4) {
        pixels.extend_from_slice(&rgba);
    }
    RgbaImage::new(width, height, pixels)
}

/// Copies a rectangle out of a frame into a bounded temporary buffer.
pub(super) fn extract_rect(image: &RgbaImage, rect: Rect) -> Result<Vec<u8>, GraphicsError> {
    let len_u64 = u64::from(rect.width)
        .checked_mul(u64::from(rect.height))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("rectangle dimensions overflow"))?;
    let len = usize::try_from(len_u64)
        .map_err(|_| GraphicsError::new("rectangle dimensions overflow"))?;
    let mut out = Vec::new();
    out.try_reserve_exact(len)
        .map_err(|_| GraphicsError::new("out of memory"))?;
    let row_bytes = usize::try_from(rect.width)
        .ok()
        .and_then(|width| width.checked_mul(4))
        .ok_or_else(|| GraphicsError::new("rectangle dimensions overflow"))?;
    for row in 0..rect.height {
        let start = ((rect.y + row) as usize)
            .checked_mul(image.width as usize)
            .and_then(|offset| offset.checked_add(rect.x as usize))
            .and_then(|offset| offset.checked_mul(4))
            .ok_or_else(|| GraphicsError::new("rectangle offset overflow"))?;
        let end = start
            .checked_add(row_bytes)
            .ok_or_else(|| GraphicsError::new("rectangle offset overflow"))?;
        let slice = image
            .pixels
            .get(start..end)
            .ok_or_else(|| GraphicsError::new("rectangle out of bounds"))?;
        out.extend_from_slice(slice);
    }
    Ok(out)
}

/// Writes a `width x height` RGBA rectangle into destination pixel data.
pub(super) fn write_rect(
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

/// Clones an RGBA image with fallible allocation.
pub(super) fn clone_image(image: &RgbaImage) -> Result<RgbaImage, GraphicsError> {
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(image.pixels.len())
        .map_err(|_| GraphicsError::new("out of memory"))?;
    pixels.extend_from_slice(&image.pixels);
    RgbaImage::new(image.width, image.height, pixels)
}

/// Returns true when two axis-aligned rectangles overlap.
pub(super) fn rects_overlap(a: Rect, b: Rect) -> bool {
    let a_right = a.x.saturating_add(a.width);
    let a_bottom = a.y.saturating_add(a.height);
    let b_right = b.x.saturating_add(b.width);
    let b_bottom = b.y.saturating_add(b.height);
    a.x < b_right && b.x < a_right && a.y < b_bottom && b.y < a_bottom
}
