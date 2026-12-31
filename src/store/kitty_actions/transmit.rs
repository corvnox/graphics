// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty transmit action application (`a=t`/`a=T`).

use alloc::vec::Vec;

use super::super::geometry::cells_for;
use super::super::replies::replace_ok_reply;
use super::super::state::GraphicsStore;
use super::super::types::PlacementSpec;
use super::metadata::placement_meta;
use crate::kitty::{KittyPlacement, KittyPlacementOptions};
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Stores a transmitted image and optional placement (`a=t`/`a=T`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_transmit(
        &mut self,
        id: Option<u32>,
        image: RgbaImage,
        placement: Option<KittyPlacement>,
        options: KittyPlacementOptions,
        row: u32,
        col: u32,
        replies: &mut [Vec<u8>],
    ) -> bool {
        let width = image.width;
        let height = image.height;
        let image_id = match self.store_image(id, image) {
            Ok(image_id) => image_id,
            Err(error) => {
                let error_id = id.unwrap_or(0);
                replace_ok_reply(replies, error_id, "ENOSPC", error.message());
                self.last_error = Some(error);
                return false;
            }
        };
        if let Some(placement) = placement {
            let meta = match placement_meta(&placement, options) {
                Ok(meta) => meta,
                Err(failure) => {
                    replace_ok_reply(
                        replies,
                        id.unwrap_or(image_id),
                        failure.code,
                        failure.error.message(),
                    );
                    self.last_error = Some(failure.error);
                    return true;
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
            if let Err(failure) = result {
                let error_id = id.unwrap_or(image_id);
                replace_ok_reply(replies, error_id, failure.code, failure.error.message());
                self.last_error = Some(failure.error);
            }
        }
        true
    }
}
