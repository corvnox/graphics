// SPDX-License-Identifier: GPL-3.0-or-later

//! Generic decoded image placement at the cursor.

use alloc::vec::Vec;

use super::super::geometry::cells_for;
use super::super::state::GraphicsStore;
use super::super::types::{GraphicsOutcome, PlacementMeta, PlacementSpec};
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Stores a decoded image and places it at the cursor.
    pub(super) fn display_image(
        &mut self,
        image: RgbaImage,
        row: u32,
        col: u32,
        cols: Option<u32>,
        rows: Option<u32>,
    ) -> GraphicsOutcome {
        let width = image.width;
        let height = image.height;
        let image_id = match self.store_image(None, image) {
            Ok(image_id) => image_id,
            Err(error) => {
                self.last_error = Some(error);
                return GraphicsOutcome::default();
            }
        };

        let cols = cols.unwrap_or_else(|| cells_for(width, self.cell_width));
        let rows = rows.unwrap_or_else(|| cells_for(height, self.cell_height));
        let result = self.add_placement(PlacementSpec {
            id: None,
            image_id,
            row,
            col,
            rows,
            cols,
            x_offset: 0,
            y_offset: 0,
            z: 0,
            meta: PlacementMeta::default(),
        });
        if let Err(failure) = result {
            self.last_error = Some(failure.error);
        }
        GraphicsOutcome {
            changed: true,
            replies: Vec::new(),
        }
    }
}
