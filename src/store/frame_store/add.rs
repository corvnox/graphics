// SPDX-License-Identifier: GPL-3.0-or-later

//! New animation frame creation and quota accounting.

use super::super::animation::{AnimationFailure, duration_ms};
use super::super::frames::{Rect, write_rect};
use super::super::state::GraphicsStore;
use super::super::types::{AnimationLimits, StoredFrame};
use super::canvas::build_canvas;
use super::quota::{check_byte_quotas, resolve_gap};
use crate::kitty::KittyFrame;

impl GraphicsStore {
    pub(super) fn add_frame(
        &mut self,
        image_id: u32,
        frame: KittyFrame,
        rect: Rect,
        image_width: u32,
        image_height: u32,
        limits: AnimationLimits,
    ) -> Result<(), AnimationFailure> {
        // New frame: gather state without holding a mutable borrow.
        let (frame_count, last_frame, duration, base_frame) = {
            let entry = self
                .images
                .get(&image_id)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
            (
                entry.frames.len(),
                entry.frames.keys().next_back().copied().unwrap_or(0),
                duration_ms(entry),
                frame.base_frame,
            )
        };
        if frame_count >= limits.max_frames || self.total_frames >= limits.max_total_frames {
            return Err(AnimationFailure::new(
                "ENOSPC",
                "animation frame quota exceeded",
            ));
        }
        let number = last_frame
            .checked_add(1)
            .ok_or_else(|| AnimationFailure::new("ENOSPC", "frame number overflow"))?;

        let mut canvas = build_canvas(
            self,
            image_id,
            base_frame,
            frame.background,
            image_width,
            image_height,
        )?;
        write_rect(
            canvas.pixels.as_mut_slice(),
            image_width,
            rect,
            &frame.image.pixels,
            frame.overwrite,
        );

        let gap = resolve_gap(frame.gap_ms, duration, &limits)?;
        let bytes = canvas.pixels.len();
        check_byte_quotas(self, bytes, &limits)?;

        let entry = self
            .images
            .get_mut(&image_id)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
        entry.frames.insert(
            number,
            StoredFrame {
                image: canvas,
                gap_ms: gap,
                transient: frame.transient,
            },
        );
        entry.bytes = entry.bytes.saturating_add(bytes);
        self.total_image_bytes = self.total_image_bytes.saturating_add(bytes);
        self.total_frames = self.total_frames.saturating_add(1);
        self.animation_bytes = self.animation_bytes.saturating_add(bytes);
        Ok(())
    }
}
