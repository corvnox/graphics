// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation quotas, playback state and per-image bookkeeping.

/// Deterministic animation quotas enforced by [`crate::GraphicsStore`].
///
/// These are separate from [`crate::Limits`] so existing image/placement
/// quotas keep their documented layout. Zero values reject the corresponding
/// resource without panicking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimationLimits {
    /// Maximum frames per animated image, including the root frame.
    pub max_frames: usize,
    /// Maximum total frames retained across all images in the store.
    pub max_total_frames: usize,
    /// Maximum total decoded bytes of non-root animation frames in the store.
    pub max_animation_bytes: usize,
    /// Maximum sum of positive frame gaps for one animation in milliseconds.
    pub max_duration_ms: u64,
    /// Maximum single positive frame gap in milliseconds.
    pub max_frame_gap_ms: u32,
    /// Maximum relative placement chain depth.
    pub max_relative_depth: usize,
}

impl Default for AnimationLimits {
    fn default() -> Self {
        Self {
            max_frames: 256,
            max_total_frames: 4096,
            max_animation_bytes: 64 * 1024 * 1024,
            max_duration_ms: 600_000,
            max_frame_gap_ms: 60_000,
            max_relative_depth: 32,
        }
    }
}

/// Animation playback state of an image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationState {
    /// Animation playback is stopped.
    Stopped,
    /// Running but stopping at the last frame until more frames arrive (`s=2`).
    Loading,
    /// Running and looping at the last frame (`s=3`).
    Running,
}

/// Playback bookkeeping attached to a stored image.
#[derive(Debug)]
pub(crate) struct AnimationData {
    pub(crate) state: AnimationState,
    pub(crate) loops: u32,
    pub(crate) loops_remaining: u32,
    pub(crate) frame_elapsed_ms: u64,
}

impl Default for AnimationData {
    fn default() -> Self {
        Self {
            state: AnimationState::Stopped,
            loops: 1,
            loops_remaining: 0,
            frame_elapsed_ms: 0,
        }
    }
}
