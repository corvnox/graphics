// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty placement metadata construction.

use super::super::geometry::meta_from_options;
use super::super::placements::PlacementFailure;
use super::super::types::PlacementMeta;
use crate::error::GraphicsError;
use crate::kitty::{KittyPlacement, KittyPlacementOptions};

/// Builds placement metadata, rejecting a partial relative parent reference.
pub(super) fn placement_meta(
    placement: &KittyPlacement,
    options: KittyPlacementOptions,
) -> Result<PlacementMeta, PlacementFailure> {
    if options.parent_image.is_some() != options.parent_placement.is_some() {
        return Err(PlacementFailure {
            code: "ENOPARENT",
            error: GraphicsError::new("parent placement not found"),
        });
    }
    Ok(meta_from_options(options, placement.x, placement.y))
}
