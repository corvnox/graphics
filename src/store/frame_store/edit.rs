// SPDX-License-Identifier: GPL-3.0-or-later

//! Existing animation frame editing.

use super::super::animation::{AnimationFailure, duration_ms, duration_with_change, validate_gap};
use super::super::frames::{Rect, write_rect};
use super::super::state::GraphicsStore;
use crate::kitty::KittyFrame;

impl GraphicsStore {
    pub(super) fn edit_frame(
        &mut self,
        image_id: u32,
        frame: KittyFrame,
        number: u32,
        rect: Rect,
        image_width: u32,
    ) -> Result<(), AnimationFailure> {
        let limits = self.animation_limits;
        // Validate the frame, gap and duration before mutating pixels.
        let duration = {
            let entry = self
                .images
                .get(&image_id)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
            if !entry.frames.contains_key(&number) {
                return Err(AnimationFailure::new("ENOENT", "frame not found"));
            }
            if let Some(gap) = frame.gap_ms {
                validate_gap(gap, limits.max_frame_gap_ms)?;
                duration_with_change(entry, Some(number), Some(gap))
            } else {
                duration_ms(entry)
            }
        };
        if duration > limits.max_duration_ms {
            return Err(AnimationFailure::new(
                "ENOSPC",
                "animation duration exceeds limit",
            ));
        }
        let entry = self
            .images
            .get_mut(&image_id)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
        let target = entry
            .frames
            .get_mut(&number)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "frame not found"))?;
        write_rect(
            target.image.pixels.as_mut_slice(),
            image_width,
            rect,
            &frame.image.pixels,
            frame.overwrite,
        );
        if let Some(gap) = frame.gap_ms {
            target.gap_ms = gap;
        }
        target.transient |= frame.transient;
        Ok(())
    }
}
