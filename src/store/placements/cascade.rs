// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement cascade removal and identifier allocation.

use alloc::collections::BTreeSet;

use super::super::state::GraphicsStore;

impl GraphicsStore {
    /// Removes a placement and every relative placement descending from it.
    pub(crate) fn remove_placement_cascade(&mut self, placement_id: u32) -> bool {
        let mut seeds = BTreeSet::new();
        seeds.insert(placement_id);
        self.remove_placements_by_ids(&seeds)
    }

    /// Removes all placements referencing an image and their descendants.
    pub(crate) fn remove_placements_for_image(&mut self, image_id: u32) -> bool {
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
    pub(crate) fn remove_placements_by_ids(&mut self, seeds: &BTreeSet<u32>) -> bool {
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
    pub(super) fn allocate_placement_id(&self) -> Option<u32> {
        let mut id = 1u32;
        loop {
            if !self.placements.iter().any(|placement| placement.id == id) {
                return Some(id);
            }
            id = id.checked_add(1)?;
        }
    }
}
