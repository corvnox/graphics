// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame creation/editing and frame deletion.

use alloc::vec::Vec;

use super::animation::{
    AnimationFailure, DEFAULT_FRAME_GAP_MS, duration_ms, duration_with_change, validate_gap,
};
use super::frames::{Rect, background_canvas, clone_image, rect_in_bounds, write_rect};
use super::state::GraphicsStore;
use super::types::{AnimationData, StoredFrame};
use crate::kitty::KittyFrame;

impl GraphicsStore {
    /// Applies `a=f`: creates or edits an animation frame.
    pub(super) fn apply_frame(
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
            return Ok(());
        }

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

        let mut canvas = if let Some(base) = base_frame {
            let entry = self
                .images
                .get(&image_id)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;
            let source = entry
                .frames
                .get(&base)
                .ok_or_else(|| AnimationFailure::new("ENOENT", "base frame not found"))?;
            clone_image(&source.image)
                .map_err(|_| AnimationFailure::new("ENOSPC", "out of memory"))?
        } else {
            background_canvas(image_width, image_height, frame.background)
                .map_err(|_| AnimationFailure::new("ENOSPC", "out of memory"))?
        };
        write_rect(
            canvas.pixels.as_mut_slice(),
            image_width,
            rect,
            &frame.image.pixels,
            frame.overwrite,
        );

        let gap = match frame.gap_ms {
            Some(gap) if gap != 0 => gap,
            _ => DEFAULT_FRAME_GAP_MS,
        };
        validate_gap(gap, limits.max_frame_gap_ms)?;
        let gap_duration = if gap > 0 { gap as u64 } else { 0 };
        if duration.saturating_add(gap_duration) > limits.max_duration_ms {
            return Err(AnimationFailure::new(
                "ENOSPC",
                "animation duration exceeds limit",
            ));
        }
        let bytes = canvas.pixels.len();
        if self
            .total_image_bytes
            .checked_add(bytes)
            .is_none_or(|total| total > self.limits.max_image_bytes)
        {
            return Err(AnimationFailure::new(
                "ENOSPC",
                "image exceeds maximum image bytes",
            ));
        }
        if self
            .animation_bytes
            .checked_add(bytes)
            .is_none_or(|total| total > limits.max_animation_bytes)
        {
            return Err(AnimationFailure::new(
                "ENOSPC",
                "animation bytes exceed limit",
            ));
        }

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

    /// Removes all non-root animation frames of an image (`d=f`/`F`).
    pub(super) fn delete_animation_frames(&mut self, image_id: u32) -> bool {
        let Some(entry) = self.images.get_mut(&image_id) else {
            return false;
        };
        let keys: Vec<u32> = entry
            .frames
            .keys()
            .copied()
            .filter(|number| *number != 1)
            .collect();
        if keys.is_empty() {
            return false;
        }
        let mut removed_bytes = 0usize;
        let mut removed_frames = 0usize;
        for key in keys {
            if let Some(frame) = entry.frames.remove(&key) {
                removed_bytes = removed_bytes.saturating_add(frame.image.pixels.len());
                removed_frames += 1;
            }
        }
        entry.bytes = entry.bytes.saturating_sub(removed_bytes);
        entry.current_frame = 1;
        entry.animation = AnimationData::default();
        self.total_image_bytes = self.total_image_bytes.saturating_sub(removed_bytes);
        self.total_frames = self.total_frames.saturating_sub(removed_frames);
        self.animation_bytes = self.animation_bytes.saturating_sub(removed_bytes);
        true
    }
}
