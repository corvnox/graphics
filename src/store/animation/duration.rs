// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation duration accounting and gap validation.

use super::super::types::StoredImage;
use super::failure::AnimationFailure;

/// Default frame gap in milliseconds for newly created animation frames.
pub(crate) const DEFAULT_FRAME_GAP_MS: i32 = 40;

/// Sums positive frame gaps of an image.
pub(crate) fn duration_ms(entry: &StoredImage) -> u64 {
    entry
        .frames
        .values()
        .filter(|frame| frame.gap_ms > 0)
        .fold(0u64, |total, frame| {
            total.saturating_add(frame.gap_ms as u64)
        })
}

/// Computes the duration if one frame's gap were replaced.
pub(crate) fn duration_with_change(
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
pub(crate) fn validate_gap(gap: i32, max_gap: u32) -> Result<(), AnimationFailure> {
    if gap > 0 && gap as u64 > u64::from(max_gap) {
        return Err(AnimationFailure::new("ENOSPC", "frame gap exceeds limit"));
    }
    Ok(())
}
