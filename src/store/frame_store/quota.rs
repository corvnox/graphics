// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame gap, duration and byte quota checks.

use super::super::animation::{AnimationFailure, DEFAULT_FRAME_GAP_MS, validate_gap};
use super::super::state::GraphicsStore;
use super::super::types::AnimationLimits;

pub(super) fn resolve_gap(
    gap_ms: Option<i32>,
    duration: u64,
    limits: &AnimationLimits,
) -> Result<i32, AnimationFailure> {
    let gap = match gap_ms {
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
    Ok(gap)
}

pub(super) fn check_byte_quotas(
    store: &GraphicsStore,
    bytes: usize,
    limits: &AnimationLimits,
) -> Result<(), AnimationFailure> {
    if store
        .total_image_bytes
        .checked_add(bytes)
        .is_none_or(|total| total > store.limits.max_image_bytes)
    {
        return Err(AnimationFailure::new(
            "ENOSPC",
            "image exceeds maximum image bytes",
        ));
    }
    if store
        .animation_bytes
        .checked_add(bytes)
        .is_none_or(|total| total > limits.max_animation_bytes)
    {
        return Err(AnimationFailure::new(
            "ENOSPC",
            "animation bytes exceed limit",
        ));
    }
    Ok(())
}
