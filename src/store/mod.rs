// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded graphics store: images, animation frames, placements and routing.
//!
//! Responsibility folder split per RFMT: public types, state/accessors,
//! image accounting, placement/relative logic, delete selectors, animation
//! state, frame pixel math, reply rewriting and protocol routing.

mod animation;
mod compose;
mod delete;
mod frame_store;
mod frames;
mod geometry;
mod images;
mod kitty_actions;
mod placements;
mod replies;
mod routing;
mod state;
mod types;

pub use state::GraphicsStore;
pub use types::{
    AnimationLimits, AnimationState, GraphicsOutcome, GraphicsPayload, Placement, PlacementMeta,
};
