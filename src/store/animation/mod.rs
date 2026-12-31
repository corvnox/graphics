// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation frame storage, control, composition and deterministic ticking.

mod advance;
mod control;
mod duration;
mod failure;
mod tick;

pub(super) use duration::{DEFAULT_FRAME_GAP_MS, duration_ms, duration_with_change, validate_gap};
pub(super) use failure::AnimationFailure;
