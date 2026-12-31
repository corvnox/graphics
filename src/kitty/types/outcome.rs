// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty decoder outcome type.

use alloc::vec::Vec;

use super::action::KittyAction;
use super::placement::KittyPlacementOptions;

/// The bounded result of handling one kitty graphics payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KittyOutcome {
    /// Actions to apply to the image store and renderer, in order.
    pub actions: Vec<KittyAction>,
    /// Protocol replies, already framed as `ESC _ G ... ESC \`.
    pub replies: Vec<Vec<u8>>,
    /// Whether the command changed image or placement state.
    pub changed: bool,
    /// Placement options parsed from the command, if any.
    pub options: KittyPlacementOptions,
}
