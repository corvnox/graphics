// SPDX-License-Identifier: GPL-3.0-or-later

//! Public values produced by the bounded kitty graphics decoder.

mod action;
mod animation;
mod delete;
mod outcome;
mod placement;

pub use action::KittyAction;
pub use animation::{KittyAnimationControl, KittyCompose, KittyFrame};
pub use delete::KittyDelete;
pub use outcome::KittyOutcome;
pub use placement::{KittyPlacement, KittyPlacementOptions};
