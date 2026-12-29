// SPDX-License-Identifier: GPL-3.0-or-later

//! Delete selector application (`a=d`) with cascade removal for relatives.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::geometry::{
    placement_intersects_cell, placement_intersects_column, placement_intersects_row,
};
use super::state::GraphicsStore;
use crate::kitty::KittyDelete;

impl GraphicsStore {
    /// Applies a kitty delete selector and reports whether the scene changed.
    pub(super) fn apply_delete(
        &mut self,
        deletion: KittyDelete,
        cursor_row: u32,
        cursor_col: u32,
    ) -> bool {
        match deletion {
            KittyDelete::All => {
                let changed = !self.images.is_empty()
                    || !self.placements.is_empty()
                    || !self.placement_meta.is_empty();
                self.images.clear();
                self.placements.clear();
                self.placement_meta.clear();
                self.total_image_bytes = 0;
                self.total_frames = 0;
                self.animation_bytes = 0;
                changed
            }
            KittyDelete::AllPlacements => {
                let changed = !self.placements.is_empty() || !self.placement_meta.is_empty();
                self.placements.clear();
                self.placement_meta.clear();
                changed
            }
            KittyDelete::Image(image_id) => self.remove_image_report(image_id),
            KittyDelete::Placement(placement_id) => self.remove_placement_cascade(placement_id),
            KittyDelete::Cell { row, col, z } => {
                let seeds: BTreeSet<u32> = self
                    .placements
                    .iter()
                    .filter(|placement| {
                        placement_intersects_cell(placement, row, col)
                            && z.is_none_or(|z| placement.z == z)
                    })
                    .map(|placement| placement.id)
                    .collect();
                if seeds.is_empty() {
                    false
                } else {
                    self.remove_placements_by_ids(&seeds)
                }
            }
            KittyDelete::Cursor => {
                let row = i32::try_from(cursor_row).unwrap_or(i32::MAX);
                let col = i32::try_from(cursor_col).unwrap_or(i32::MAX);
                let seeds: BTreeSet<u32> = self
                    .placements
                    .iter()
                    .filter(|placement| placement_intersects_cell(placement, row, col))
                    .map(|placement| placement.id)
                    .collect();
                if seeds.is_empty() {
                    false
                } else {
                    self.remove_placements_by_ids(&seeds)
                }
            }
            KittyDelete::Column(col) => {
                let seeds: BTreeSet<u32> = self
                    .placements
                    .iter()
                    .filter(|placement| placement_intersects_column(placement, col))
                    .map(|placement| placement.id)
                    .collect();
                if seeds.is_empty() {
                    false
                } else {
                    self.remove_placements_by_ids(&seeds)
                }
            }
            KittyDelete::Row(row) => {
                let seeds: BTreeSet<u32> = self
                    .placements
                    .iter()
                    .filter(|placement| placement_intersects_row(placement, row))
                    .map(|placement| placement.id)
                    .collect();
                if seeds.is_empty() {
                    false
                } else {
                    self.remove_placements_by_ids(&seeds)
                }
            }
            KittyDelete::Range { start, end } => {
                if start > end {
                    return false;
                }
                let ids: Vec<u32> = self.images.range(start..=end).map(|(id, _)| *id).collect();
                let mut changed = false;
                for id in ids {
                    changed |= self.remove_image_report(id);
                }
                changed
            }
            KittyDelete::Frames(image_id) => self.delete_animation_frames(image_id),
            KittyDelete::Ignore => false,
        }
    }

    /// Removes an image and reports whether anything was removed.
    fn remove_image_report(&mut self, image_id: u32) -> bool {
        let had_image = self.images.contains_key(&image_id);
        let before = self.placements.len();
        self.remove_image(image_id);
        had_image || self.placements.len() != before
    }
}
