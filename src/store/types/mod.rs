// SPDX-License-Identifier: GPL-3.0-or-later

//! Public store payload/placement types, animation quotas and internal state.

mod animation;
mod outcome;
mod payload;
mod placement;
mod stored;

pub(super) use animation::AnimationData;
pub use animation::{AnimationLimits, AnimationState};
pub use outcome::GraphicsOutcome;
pub use payload::GraphicsPayload;
pub(super) use placement::PlacementSpec;
pub use placement::{Placement, PlacementMeta};
pub(super) use stored::{StoredFrame, StoredImage};
