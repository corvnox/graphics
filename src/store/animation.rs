// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame storage, control, composition and deterministic ticking.

use alloc::vec::Vec;

use super::state::GraphicsStore;
use super::types::{AnimationState, StoredImage};
use crate::error::GraphicsError;
use crate::kitty::KittyAnimationControl;

/// Maximum state transitions performed per image in one `tick_ms` call.
const MAX_TICK_STEPS: usize = 4096;

/// Default frame gap in milliseconds for newly created animation frames.
pub(super) const DEFAULT_FRAME_GAP_MS: i32 = 40;

/// An animation failure carrying a kitty protocol error code.
pub(super) struct AnimationFailure {
    pub(super) code: &'static str,
    pub(super) error: GraphicsError,
}

impl AnimationFailure {
    pub(super) fn new(code: &'static str, message: &'static str) -> Self {
        Self {
            code,
            error: GraphicsError::new(message),
        }
    }
}

impl GraphicsStore {
    /// Advances all running animations by `elapsed_ms` without reading a clock.
    ///
    /// Frame selection is deterministic: each frame is shown for its stored
    /// gap; gapless frames (or the root frame with gap zero) are skipped
    /// immediately. Loading mode (`s=2`) stops at the last frame, while normal
    /// mode (`s=3`) loops according to the loop count. Per-call transition work
    /// is bounded to [`MAX_TICK_STEPS`] per image. Returns `true` when any
    /// displayed frame changed.
    pub fn tick_ms(&mut self, elapsed_ms: u64) -> bool {
        if elapsed_ms == 0 {
            return false;
        }
        let ids: Vec<u32> = self.images.keys().copied().collect();
        let mut changed = false;
        for id in ids {
            if let Some(entry) = self.images.get_mut(&id)
                && advance_entry(entry, elapsed_ms)
            {
                changed = true;
            }
        }
        changed
    }

    /// Alias for [`GraphicsStore::tick_ms`].
    pub fn advance_animation(&mut self, elapsed_ms: u64) -> bool {
        self.tick_ms(elapsed_ms)
    }

    /// Applies `a=a`: controls animation playback, current frame, gaps and loops.
    pub(super) fn apply_control_animation(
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

/// Sums positive frame gaps of an image.
pub(super) fn duration_ms(entry: &StoredImage) -> u64 {
    entry
        .frames
        .values()
        .filter(|frame| frame.gap_ms > 0)
        .fold(0u64, |total, frame| {
            total.saturating_add(frame.gap_ms as u64)
        })
}

/// Computes the duration if one frame's gap were replaced.
pub(super) fn duration_with_change(
    entry: &StoredImage,
    frame_number: Option<u32>,
    gap: Option<i32>,
) -> u64 {
    entry
        .frames
        .iter()
        .map(|(number, frame)| {
            let value = if Some(*number) == frame_number {
                gap.unwrap_or(frame.gap_ms)
            } else {
                frame.gap_ms
            };
            if value > 0 { value as u64 } else { 0 }
        })
        .fold(0u64, u64::saturating_add)
}

/// Validates a frame gap against the configured per-frame limit.
pub(super) fn validate_gap(gap: i32, max_gap: u32) -> Result<(), AnimationFailure> {
    if gap > 0 && gap as u64 > u64::from(max_gap) {
        return Err(AnimationFailure::new("ENOSPC", "frame gap exceeds limit"));
    }
    Ok(())
}

/// Advances one image's animation, returning true when the visible frame changed.
fn advance_entry(entry: &mut StoredImage, elapsed_ms: u64) -> bool {
    if entry.animation.state == AnimationState::Stopped {
        return false;
    }
    let mut remaining = elapsed_ms;
    let mut steps = 0usize;
    let mut changed = false;
    while steps < MAX_TICK_STEPS {
        let Some(current) = entry.frames.get(&entry.current_frame) else {
            break;
        };
        let gap = current.gap_ms;
        if gap <= 0 {
            if !step_frame(entry) {
                break;
            }
            changed = true;
            steps += 1;
            continue;
        }
        let gap = gap as u64;
        let elapsed = entry.animation.frame_elapsed_ms;
        if elapsed.saturating_add(remaining) < gap {
            entry.animation.frame_elapsed_ms = elapsed.saturating_add(remaining);
            break;
        }
        let consumed = gap.saturating_sub(elapsed);
        remaining = remaining.saturating_sub(consumed);
        entry.animation.frame_elapsed_ms = 0;
        if !step_frame(entry) {
            break;
        }
        changed = true;
        steps += 1;
        if remaining == 0 {
            break;
        }
    }
    changed
}

/// Moves `current_frame` to the next frame or loops/stops at the end.
fn step_frame(entry: &mut StoredImage) -> bool {
    let next = entry
        .current_frame
        .checked_add(1)
        .and_then(|start| entry.frames.range(start..).next())
        .map(|(number, _)| *number);
    if let Some(next) = next {
        entry.current_frame = next;
        entry.animation.frame_elapsed_ms = 0;
        return true;
    }
    let Some(first) = entry.frames.keys().next().copied() else {
        return false;
    };
    match entry.animation.state {
        AnimationState::Stopped | AnimationState::Loading => false,
        AnimationState::Running => {
            if first == entry.current_frame {
                return false;
            }
            if entry.animation.loops <= 1 {
                entry.current_frame = first;
                entry.animation.frame_elapsed_ms = 0;
                true
            } else if entry.animation.loops_remaining > 0 {
                entry.animation.loops_remaining -= 1;
                entry.current_frame = first;
                entry.animation.frame_elapsed_ms = 0;
                true
            } else {
                entry.animation.state = AnimationState::Stopped;
                false
            }
        }
    }
}
