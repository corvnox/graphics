// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement insertion, relative placement validation and cascade removal.

use alloc::collections::BTreeSet;

use super::state::GraphicsStore;
use super::types::{Placement, PlacementSpec};
use crate::error::GraphicsError;

/// A placement failure carrying a kitty protocol error code.
pub(super) struct PlacementFailure {
    pub(super) code: &'static str,
    pub(super) error: GraphicsError,
}

impl PlacementFailure {
    pub(super) fn new(code: &'static str, message: &'static str) -> Self {
        Self {
            code,
            error: GraphicsError::new(message),
        }
    }
}

impl GraphicsStore {
    /// Adds a placement, replacing an existing placement with the same id and
    /// evicting the oldest placement when the placement quota is reached.
    ///
    /// Relative placements resolve their anchor from the parent placement and
    /// reject missing parents, cycles and chains deeper than the configured
    /// limit.
    pub(super) fn add_placement(&mut self, spec: PlacementSpec) -> Result<(), PlacementFailure> {
        if self.limits.max_placements == 0 {
            return Err(PlacementFailure::new("ENOSPC", "placement quota exceeded"));
        }
        if spec.meta.unicode_placeholder && spec.meta.parent.is_some() {
            return Err(PlacementFailure::new(
                "EINVAL",
                "virtual placement cannot be relative",
            ));
        }

        let requested = match spec.id {
            Some(id) if id != 0 => Some(id),
            _ => None,
        };
        let existing_index = requested.and_then(|id| {
            self.placements
                .iter()
                .position(|placement| placement.id == id)
        });
        let id = match requested {
            Some(id) => id,
            None => self
                .allocate_placement_id()
                .ok_or_else(|| PlacementFailure::new("ENOSPC", "no free placement id"))?,
        };

        let rows = spec.rows.max(1);
        let cols = spec.cols.max(1);
        let mut row = i32::try_from(spec.row).unwrap_or(i32::MAX);
        let mut col = i32::try_from(spec.col).unwrap_or(i32::MAX);

        if let Some(parent) = spec.meta.parent {
            let parent_placement = self
                .placements
                .iter()
                .find(|placement| placement.image_id == parent.0 && placement.id == parent.1)
                .copied()
                .ok_or_else(|| PlacementFailure::new("ENOPARENT", "parent placement not found"))?;
            let new_pair = (spec.image_id, id);
            let mut current = parent;
            let mut depth = 0usize;
            loop {
                if current == new_pair {
                    return Err(PlacementFailure::new("ECYCLE", "relative placement cycle"));
                }
                let Some(placement) = self
                    .placements
                    .iter()
                    .find(|placement| placement.image_id == current.0 && placement.id == current.1)
                else {
                    return Err(PlacementFailure::new(
                        "ENOPARENT",
                        "parent placement not found",
                    ));
                };
                depth += 1;
                if depth > self.animation_limits.max_relative_depth {
                    return Err(PlacementFailure::new(
                        "ETOODEEP",
                        "relative placement chain too deep",
                    ));
                }
                match self
                    .placement_meta
                    .get(&placement.id)
                    .and_then(|meta| meta.parent)
                {
                    Some(next) => current = next,
                    None => break,
                }
            }
            row = parent_placement.row.saturating_add(spec.meta.v_offset);
            col = parent_placement.col.saturating_add(spec.meta.h_offset);
        }

        let placement = Placement {
            id,
            image_id: spec.image_id,
            row,
            col,
            rows,
            cols,
            x_offset: spec.x_offset,
            y_offset: spec.y_offset,
            z: spec.z,
        };

        if let Some(index) = existing_index {
            self.placements.remove(index);
            self.placements.push(placement);
            self.placement_meta.insert(id, spec.meta);
            return Ok(());
        }

        while self.placements.len() >= self.limits.max_placements {
            let victim_id = self.placements[0].id;
            self.remove_placement_cascade(victim_id);
        }
        self.placements.push(placement);
        self.placement_meta.insert(id, spec.meta);
        Ok(())
    }

    /// Removes a placement and every relative placement descending from it.
    pub(super) fn remove_placement_cascade(&mut self, placement_id: u32) -> bool {
        let mut seeds = BTreeSet::new();
        seeds.insert(placement_id);
        self.remove_placements_by_ids(&seeds)
    }

    /// Removes all placements referencing an image and their descendants.
    pub(super) fn remove_placements_for_image(&mut self, image_id: u32) -> bool {
        let seeds: BTreeSet<u32> = self
            .placements
            .iter()
            .filter(|placement| placement.image_id == image_id)
            .map(|placement| placement.id)
            .collect();
        if seeds.is_empty() {
            return false;
        }
        self.remove_placements_by_ids(&seeds)
    }

    /// Expands seed placement ids through relative children and removes them.
    pub(super) fn remove_placements_by_ids(&mut self, seeds: &BTreeSet<u32>) -> bool {
        let mut removed = seeds.clone();
        loop {
            let mut pairs: BTreeSet<(u32, u32)> = BTreeSet::new();
            for placement in &self.placements {
                if removed.contains(&placement.id) {
                    pairs.insert((placement.image_id, placement.id));
                }
            }
            let mut changed = false;
            for placement in &self.placements {
                if removed.contains(&placement.id) {
                    continue;
                }
                if let Some(parent) = self
                    .placement_meta
                    .get(&placement.id)
                    .and_then(|meta| meta.parent)
                    && pairs.contains(&parent)
                {
                    removed.insert(placement.id);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let before = self.placements.len();
        self.placements
            .retain(|placement| !removed.contains(&placement.id));
        for id in &removed {
            self.placement_meta.remove(id);
        }
        self.placements.len() != before
    }

    /// Returns the first unused positive placement identifier.
    fn allocate_placement_id(&self) -> Option<u32> {
        let mut id = 1u32;
        loop {
            if !self.placements.iter().any(|placement| placement.id == id) {
                return Some(id);
            }
            id = id.checked_add(1)?;
        }
    }
}
