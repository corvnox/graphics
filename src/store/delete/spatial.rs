// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell, cursor, column and row placement delete helpers.

use alloc::collections::BTreeSet;

use super::super::geometry::{
    placement_intersects_cell, placement_intersects_column, placement_intersects_row,
};
use super::super::state::GraphicsStore;

impl GraphicsStore {
    pub(super) fn remove_cell(&mut self, row: i32, col: i32, z: Option<i32>) -> bool {
        let seeds: BTreeSet<u32> = self
            .placements
            .iter()
            .filter(|placement| {
                placement_intersects_cell(placement, row, col) && z.is_none_or(|z| placement.z == z)
            })
            .map(|placement| placement.id)
            .collect();
        if seeds.is_empty() {
            false
        } else {
            self.remove_placements_by_ids(&seeds)
        }
    }

    pub(super) fn remove_cursor(&mut self, cursor_row: u32, cursor_col: u32) -> bool {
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

    pub(super) fn remove_column(&mut self, col: i32) -> bool {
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

    pub(super) fn remove_row(&mut self, row: i32) -> bool {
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
}
