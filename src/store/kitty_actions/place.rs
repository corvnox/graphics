// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty place action application (`a=p`).

use alloc::vec::Vec;

use super::super::geometry::cells_for;
use super::super::replies::replace_ok_reply;
use super::super::state::GraphicsStore;
use super::super::types::PlacementSpec;
use super::metadata::placement_meta;
use crate::error::GraphicsError;
use crate::kitty::{KittyPlacement, KittyPlacementOptions};

impl GraphicsStore {
    /// Places a previously transmitted image (`a=p`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_place(
        &mut self,
        image_id: u32,
        placement: KittyPlacement,
        options: KittyPlacementOptions,
        row: u32,
        col: u32,
        replies: &mut [Vec<u8>],
    ) -> bool {
        let Some((width, height)) = self.touch_and_dimensions(image_id) else {
            let error = GraphicsError::new("kitty image not found");
            replace_ok_reply(replies, image_id, "ENOENT", error.message());
            self.last_error = Some(error);
            return false;
        };
        let meta = match placement_meta(&placement, options) {
            Ok(meta) => meta,
            Err(failure) => {
                replace_ok_reply(replies, image_id, failure.code, failure.error.message());
                self.last_error = Some(failure.error);
                return false;
            }
        };
        let cols = placement
            .cols
            .unwrap_or_else(|| cells_for(width, self.cell_width));
        let rows = placement
            .rows
            .unwrap_or_else(|| cells_for(height, self.cell_height));
        let result = self.add_placement(PlacementSpec {
            id: placement.id,
            image_id,
            row,
            col,
            rows,
            cols,
            x_offset: placement.x_pixel,
            y_offset: placement.y_pixel,
            z: placement.z,
            meta,
        });
        match result {
            Ok(()) => true,
            Err(failure) => {
                replace_ok_reply(replies, image_id, failure.code, failure.error.message());
                self.last_error = Some(failure.error);
                false
            }
        }
    }
}
