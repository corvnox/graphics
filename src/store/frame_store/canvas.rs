// SPDX-License-Identifier: GPL-3.0-or-later

//! New animation frame canvas construction.

use super::super::animation::AnimationFailure;
use super::super::frames::{background_canvas, clone_image};
use super::super::state::GraphicsStore;
use crate::types::RgbaImage;

pub(super) fn build_canvas(
    store: &GraphicsStore,
    image_id: u32,
    base_frame: Option<u32>,
    background: u32,
    image_width: u32,
    image_height: u32,
) -> Result<RgbaImage, AnimationFailure> {
    if let Some(base) = base_frame {
        let entry = store
            .images
            .get(&image_id)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
        let source = entry
            .frames
            .get(&base)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "base frame not found"))?;
        clone_image(&source.image).map_err(|_| AnimationFailure::new("ENOSPC", "out of memory"))
    } else {
        background_canvas(image_width, image_height, background)
            .map_err(|_| AnimationFailure::new("ENOSPC", "out of memory"))
    }
}
