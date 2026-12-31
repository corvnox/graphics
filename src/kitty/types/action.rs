// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty renderer action types.

use super::animation::{KittyAnimationControl, KittyCompose, KittyFrame};
use super::delete::KittyDelete;
use super::placement::KittyPlacement;
use crate::types::RgbaImage;

/// A renderer-facing action produced by a kitty graphics command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KittyAction {
    /// A completed image transmission (`a=t` or `a=T`).
    Transmit {
        /// Image id (`i` key), if non-zero.
        id: Option<u32>,
        /// Decoded RGBA image.
        image: RgbaImage,
        /// Placement for `a=T`, absent for `a=t`.
        placement: Option<KittyPlacement>,
    },
    /// A placement of a previously transmitted image (`a=p`).
    Place {
        /// Image id to place; always non-zero.
        image_id: u32,
        /// Placement geometry and identifiers.
        placement: KittyPlacement,
    },
    /// A delete operation (`a=d`).
    Delete(KittyDelete),
    /// A query command (`a=q`).
    Query {
        /// Query id (`i` key), if non-zero.
        id: Option<u32>,
    },
    /// An animation frame transmission (`a=f`).
    Frame {
        /// Target image id; always non-zero.
        image_id: u32,
        /// Decoded frame rectangle and composition parameters.
        frame: KittyFrame,
    },
    /// Animation playback control (`a=a`).
    ControlAnimation {
        /// Target image id; always non-zero.
        image_id: u32,
        /// Playback, current frame, gap or loop updates.
        control: KittyAnimationControl,
    },
    /// Compose one animation frame rectangle onto another (`a=c`).
    Compose {
        /// Target image id; always non-zero.
        image_id: u32,
        /// Source/destination frame rectangles and mode.
        compose: KittyCompose,
    },
}
