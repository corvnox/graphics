// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-image animation advance and frame stepping.

use super::super::types::{AnimationState, StoredImage};

/// Maximum state transitions performed per image in one `tick_ms` call.
const MAX_TICK_STEPS: usize = 4096;

/// Advances one image's animation, returning true when the visible frame changed.
pub(super) fn advance_entry(entry: &mut StoredImage, elapsed_ms: u64) -> bool {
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
