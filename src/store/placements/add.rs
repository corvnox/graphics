// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement insertion, replacement and quota eviction.

use super::super::state::GraphicsStore;
use super::super::types::{Placement, PlacementSpec};
use super::failure::PlacementFailure;

impl GraphicsStore {
    /// Adds a placement, replacing an existing placement with the same id and
    /// evicting the oldest placement when the placement quota is reached.
    ///
    /// Relative placements resolve their anchor from the parent placement and
    /// reject missing parents, cycles and chains deeper than the configured
    /// limit.
    pub(crate) fn add_placement(&mut self, spec: PlacementSpec) -> Result<(), PlacementFailure> {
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
            let (relative_row, relative_col) = self.relative_anchor(&spec, id, parent)?;
            row = relative_row;
            col = relative_col;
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
}
