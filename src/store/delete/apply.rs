// SPDX-License-Identifier: GPL-3.0-or-later

//! Kitty delete selector dispatch.

use super::super::state::GraphicsStore;
use crate::kitty::KittyDelete;

impl GraphicsStore {
    /// Applies a kitty delete selector and reports whether the scene changed.
    pub(crate) fn apply_delete(
        &mut self,
        deletion: KittyDelete,
        cursor_row: u32,
        cursor_col: u32,
    ) -> bool {
        match deletion {
            KittyDelete::All => self.clear_images_report(),
            KittyDelete::AllPlacements => self.clear_placements_report(),
            KittyDelete::Image(image_id) => self.remove_image_report(image_id),
            KittyDelete::Placement(placement_id) => self.remove_placement_cascade(placement_id),
            KittyDelete::Cell { row, col, z } => self.remove_cell(row, col, z),
            KittyDelete::Cursor => self.remove_cursor(cursor_row, cursor_col),
            KittyDelete::Column(col) => self.remove_column(col),
            KittyDelete::Row(row) => self.remove_row(row),
            KittyDelete::Range { start, end } => self.remove_image_range(start, end),
            KittyDelete::Frames(image_id) => self.delete_animation_frames(image_id),
            KittyDelete::Ignore => false,
        }
    }
}
