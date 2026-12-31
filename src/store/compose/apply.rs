// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty `a=c` compose application.

use super::super::animation::AnimationFailure;
use super::super::frames::{extract_rect, rects_overlap, write_rect};
use super::super::state::GraphicsStore;
use super::geometry::resolve_rects;
use crate::kitty::KittyCompose;

impl GraphicsStore {
    /// Applies `a=c`: composes a rectangle between two animation frames.
    pub(crate) fn apply_compose(
        &mut self,
        image_id: u32,
        compose: KittyCompose,
    ) -> Result<(), AnimationFailure> {
        let (image_width, image_height) = {
            let entry = self
                .images
                .get(&image_id)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
            let root = entry
                .frames
                .get(&1)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
            (root.image.width, root.image.height)
        };
        let source_frame = compose
            .source_frame
            .ok_or_else(|| AnimationFailure::new("ENOENT", "source frame not found"))?;
        let dest_frame = compose
            .dest_frame
            .ok_or_else(|| AnimationFailure::new("ENOENT", "destination frame not found"))?;
        {
            let entry = self
                .images
                .get(&image_id)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
            if !entry.frames.contains_key(&source_frame) || !entry.frames.contains_key(&dest_frame)
            {
                return Err(AnimationFailure::new("ENOENT", "frame not found"));
            }
        }
        let (dest_rect, source_rect) = resolve_rects(image_width, image_height, compose)?;
        if source_frame == dest_frame && rects_overlap(source_rect, dest_rect) {
            return Err(AnimationFailure::new(
                "EINVAL",
                "overlapping compose rectangles on the same frame",
            ));
        }

        let source_pixels = {
            let entry = self
                .images
                .get(&image_id)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
            let source = entry
                .frames
                .get(&source_frame)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "frame not found"))?;
            extract_rect(&source.image, source_rect)
                .map_err(|_| AnimationFailure::new("ENOSPC", "out of memory"))?
        };
        let entry = self
            .images
            .get_mut(&image_id)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
        let dest = entry
            .frames
            .get_mut(&dest_frame)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "frame not found"))?;
        write_rect(
            dest.image.pixels.as_mut_slice(),
            image_width,
            dest_rect,
            &source_pixels,
            compose.overwrite,
        );
        Ok(())
    }
}
