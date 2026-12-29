// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 and Sixel payload routing and generic placement at the cursor.

use alloc::vec::Vec;

use super::geometry::cells_for;
use super::state::GraphicsStore;
use super::types::{GraphicsOutcome, PlacementMeta, PlacementSpec};
use crate::iterm2::Iterm2Action;
use crate::sixel::decode_sixel;
use crate::types::RgbaImage;

impl GraphicsStore {
    /// Routes and applies an iTerm2 payload.
    pub(super) fn handle_iterm2(&mut self, payload: &[u8], row: u32, col: u32) -> GraphicsOutcome {
        let limits = self.limits;
        let cell_width = self.cell_width;
        let cell_height = self.cell_height;
        let action = match self
            .iterm2
            .handle(payload, &limits, cell_width, cell_height)
        {
            Ok(action) => action,
            Err(error) => {
                self.last_error = Some(error);
                return GraphicsOutcome::default();
            }
        };

        let Some(action) = action else {
            return GraphicsOutcome::default();
        };
        match action {
            Iterm2Action::Ignore => GraphicsOutcome::default(),
            Iterm2Action::Display { image, cols, rows } => {
                self.display_image(image, row, col, cols, rows)
            }
        }
    }

    /// Routes and applies a sixel payload.
    pub(super) fn handle_sixel(
        &mut self,
        params: [u32; 3],
        payload: &[u8],
        row: u32,
        col: u32,
    ) -> GraphicsOutcome {
        let limits = self.limits;
        match decode_sixel(params, payload, &limits) {
            Ok(image) => self.display_image(image, row, col, None, None),
            Err(error) => {
                self.last_error = Some(error);
                GraphicsOutcome::default()
            }
        }
    }

    /// Stores a decoded image and places it at the cursor.
    fn display_image(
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
