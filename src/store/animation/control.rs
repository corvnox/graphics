// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty `a=a` animation playback control application.

use super::super::state::GraphicsStore;
use super::super::types::AnimationState;
use super::duration::{duration_with_change, validate_gap};
use super::failure::AnimationFailure;
use crate::kitty::KittyAnimationControl;

impl GraphicsStore {
    /// Applies `a=a`: controls animation playback, current frame, gaps and loops.
    pub(crate) fn apply_control_animation(
        &mut self,
        image_id: u32,
        control: KittyAnimationControl,
    ) -> Result<(), AnimationFailure> {
        let max_gap = self.animation_limits.max_frame_gap_ms;
        let max_duration = self.animation_limits.max_duration_ms;
        let entry = self
            .images
            .get_mut(&image_id)
            .ok_or_else(|| AnimationFailure::new("ENOENT", "image not found"))?;

        if let Some(gap) = control.gap_ms {
            let frame_number = control
                .frame
                .ok_or_else(|| AnimationFailure::new("EINVAL", "animation frame required"))?;
            validate_gap(gap, max_gap)?;
            if !entry.frames.contains_key(&frame_number) {
                return Err(AnimationFailure::new("ENOENT", "frame not found"));
            }
            if duration_with_change(entry, Some(frame_number), Some(gap)) > max_duration {
                return Err(AnimationFailure::new(
                    "ENOSPC",
                    "animation duration exceeds limit",
                ));
            }
            if let Some(frame) = entry.frames.get_mut(&frame_number) {
                frame.gap_ms = gap;
            }
        }
        if let Some(current) = control.current_frame {
            if !entry.frames.contains_key(&current) {
                return Err(AnimationFailure::new("ENOENT", "frame not found"));
            }
            entry.current_frame = current;
            entry.animation.frame_elapsed_ms = 0;
        }
        if let Some(loops) = control.loops {
            entry.animation.loops = loops;
            entry.animation.loops_remaining = loops.saturating_sub(1);
        }
        if let Some(state) = control.state {
            let new_state = match state {
                1 => AnimationState::Stopped,
                2 => AnimationState::Loading,
                3 => AnimationState::Running,
                _ => {
                    return Err(AnimationFailure::new("EINVAL", "invalid animation state"));
                }
            };
            entry.animation.state = new_state;
            entry.animation.frame_elapsed_ms = 0;
            entry.animation.loops_remaining = if new_state == AnimationState::Stopped {
                0
            } else {
                entry.animation.loops.saturating_sub(1)
            };
        }
        Ok(())
    }
}
