// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame action entry and rectangle bounds checks.

use super::super::animation::AnimationFailure;
use super::super::frames::{Rect, rect_in_bounds};
use super::super::state::GraphicsStore;
use crate::kitty::KittyFrame;

impl GraphicsStore {
    /// Applies `a=f`: creates or edits an animation frame.
    pub(crate) fn apply_frame(
        &mut self,
        image_id: u32,
        frame: KittyFrame,
    ) -> Result<(), AnimationFailure> {
        let limits = self.animation_limits;
        let rect = Rect {
            x: frame.x,
            y: frame.y,
            width: frame.image.width,
            height: frame.image.height,
        };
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
        if !rect_in_bounds(image_width, image_height, rect) {
            return Err(AnimationFailure::new(
                "EINVAL",
                "frame rectangle out of bounds",
            ));
        }

        if let Some(number) = frame.number {
            return self.edit_frame(image_id, frame, number, rect, image_width);
        }
        self.add_frame(image_id, frame, rect, image_width, image_height, limits)
    }
}
